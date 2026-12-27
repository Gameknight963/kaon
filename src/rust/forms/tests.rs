use super::*;
use crate::element::find;
use crate::page::{Page, click};
use blitz_traits::events::{BlitzBeforeInputEvent, BlitzInputType, EventDispatchSource};
use blitz_traits::time::Timestamp;

fn test_page(html: &CStr, test: impl FnOnce(&mut Page, Handle)) {
    let app = create();
    let window = unsafe { create_window(app, c"Forms".as_ptr(), html.as_ptr()) };
    let mut page = Page::for_test(window);
    test(&mut page, get_document(window));
    drop(page);
    assert_eq!(destroy_app(app), Status::Ok);
}

fn input(page: &mut Page, node: Node, composing: bool) {
    let event = BlitzBeforeInputEvent {
        input_type: if composing {
            BlitzInputType::InsertCompositionText
        } else {
            BlitzInputType::InsertText
        },
        data: Some("typed".into()),
        is_composing: composing,
    };
    page.inner_mut().queue_event(DomEvent::new(
        NodeId::from_u64(node.id),
        DomEventData::BeforeInput(event),
        EventDispatchSource::UserAgent,
        Timestamp::ZERO,
    ));
    assert!(page.poll(None));
}

fn record(element: Element, log: &RefCell<Vec<String>>, types: &[&CStr]) {
    extern "C" fn log_event(event: &events::Event, user: *mut c_void) {
        let log = unsafe { &*user.cast::<RefCell<Vec<String>>>() };
        let name = unsafe { CStr::from_ptr(events::get_type(event)) };
        log.borrow_mut().push(name.to_string_lossy().into_owned());
    }
    for name in types {
        let key = unsafe {
            events::add(
                element,
                name.as_ptr(),
                Some(log_event),
                std::ptr::from_ref(log).cast_mut().cast(),
            )
        };
        assert_ne!(key.id, 0);
    }
}

#[test]
fn clicks_respect_radio_ownership_and_reset() {
    test_page(
        c"<form id=f><input type=radio id=a checked name=x><input type=radio id=b name=x>
        <input type=checkbox id=box name=x checked><button id=r type=reset>Reset</button></form>
        <form><input id=c type=radio name=x checked></form>",
        |page, doc| {
            let [form, a, b, checkbox, other, reset] =
                [c"f", c"a", c"b", c"box", c"c", c"r"].map(|id| unsafe { find(doc, id.as_ptr()) });
            let log = RefCell::new(Vec::new());
            record(form, &log, &[c"input", c"change", c"reset"]);
            let group =
                || [a, b, checkbox, other].map(|e| e.read(|_, n| Some(checked(n))).unwrap());
            assert_eq!(group(), [true, false, true, true]);
            click(page, b);
            assert_eq!(group(), [false, true, true, true]);
            click(page, b);
            assert_eq!(*log.borrow(), ["input", "change"]);
            click(page, checkbox);
            assert_eq!(group(), [false, true, false, true]);
            click(page, reset);
            assert_eq!(group(), [true, false, true, true]);
            assert_eq!(
                *log.borrow(),
                ["input", "change", "input", "change", "reset"]
            );
        },
    );
}

#[test]
fn tab_skips_disabled_and_hidden_controls_and_detaching_blurs() {
    test_page(
        c"<input id=a><input disabled id=b><input type=hidden><button id=c>Next</button>",
        |page, doc| {
            let [first, disabled, next] =
                [c"a", c"b", c"c"].map(|id| unsafe { find(doc, id.as_ptr()) });
            let body = parent(first);
            assert_eq!(actions::focus(first), Status::Ok);
            press(page, first, "Tab");
            assert_eq!(actions::active(doc).id, next.id);
            assert_eq!(detach(next), Status::Ok);
            assert_eq!(actions::active(doc).id, 0);
            assert_eq!(append(body, next), Status::Ok);
            assert_eq!(actions::active(doc).id, 0);
            assert_eq!(
                disabled.edit(|dom, id, state| {
                    state
                        .controls
                        .change_attribute(dom, id, attr("disabled"), None);
                    Ok(())
                }),
                Status::Ok
            );
            assert_eq!(actions::focus(first), Status::Ok);
            press(page, first, "Tab");
            assert_eq!(actions::active(doc).id, disabled.id);
        },
    );
}

#[test]
fn moving_a_radio_preserves_its_live_checkedness() {
    test_page(
        c"<form id=f><input id=a type=radio name=x checked><input id=b type=radio name=x></form>",
        |page, doc| {
            let [form, a, b] = [c"f", c"a", c"b"].map(|id| unsafe { find(doc, id.as_ptr()) });
            click(page, b);
            assert_eq!(detach(a), Status::Ok);
            assert_eq!(append(form, a), Status::Ok);
            assert_eq!(a.read(|_, n| Some(checked(n))), Some(false));
            assert_eq!(b.read(|_, n| Some(checked(n))), Some(true));
        },
    );
}

fn press(page: &mut Page, node: Node, key: &str) {
    use blitz_traits::events::{BlitzKeyEvent, KeyState};
    let key = BlitzKeyEvent {
        key: key.parse().unwrap(),
        code: key.parse().unwrap(),
        modifiers: Default::default(),
        location: Default::default(),
        is_auto_repeating: false,
        is_composing: false,
        state: KeyState::Pressed,
        text: None,
    };
    page.inner_mut().queue_event(DomEvent::new(
        NodeId::from_u64(node.id),
        DomEventData::KeyDown(key),
        EventDispatchSource::UserAgent,
        Timestamp::ZERO,
    ));
    assert!(page.poll(None));
}

#[test]
fn select_renders_and_user_selection_fires_once_per_change() {
    test_page(
        c"<select id=s><option id=a>Red</option><option disabled>Green</option>
        <optgroup label=group><option id=b>Blue</option></optgroup></select>",
        |page, doc| {
            let [select, a, b] = [c"s", c"a", c"b"].map(|id| unsafe { find(doc, id.as_ptr()) });
            let log = RefCell::new(Vec::new());
            record(select, &log, &[c"input", c"change"]);
            let display = |node: Node| {
                node.read(|dom, n| Some(dom.resolved_style_value(n.id, "display")))
                    .unwrap()
            };
            let value = || {
                select
                    .read(|_, n| Some(options::select_value(n).into_owned()))
                    .unwrap()
            };
            page.inner_mut().resolve_at_frame_time();
            assert_eq!(display(a), "block");
            assert_eq!(display(b), "none");
            assert_eq!(value(), "Red");
            click(page, select);
            page.inner_mut().resolve_at_frame_time();
            assert_eq!(display(b), "block");
            let rect = page
                .inner()
                .get_client_bounding_rect(NodeId::from_u64(b.id))
                .unwrap();
            assert!(rect.width > 0. && rect.height > 0.);
            click(page, b);
            page.inner_mut().resolve_at_frame_time();
            assert_eq!(value(), "Blue");
            assert_eq!(display(a), "none");
            assert_eq!(display(b), "block");
            assert_eq!(*log.borrow(), ["input", "change"]);
            press(page, select, "ArrowUp");
            assert_eq!(value(), "Red");
            press(page, select, "ArrowUp");
            assert_eq!(*log.borrow(), ["input", "change", "input", "change"]);
            press(page, select, "Enter");
            page.inner_mut().resolve_at_frame_time();
            assert_eq!(display(b), "block");
            assert_eq!(actions::blur(select), Status::Ok);
            assert!(page.poll(None));
            page.inner_mut().resolve_at_frame_time();
            assert_eq!(display(b), "none");
        },
    );
}

#[test]
fn enter_activates_the_submit_button_and_respects_cancellation() {
    extern "C" fn cancel(event: &events::Event, _: *mut c_void) {
        events::prevent_default(event);
    }
    test_page(
        c"<form id=f><input id=i><button id=b>Send</button></form>",
        |page, doc| {
            let [form, input, button] =
                [c"f", c"i", c"b"].map(|id| unsafe { find(doc, id.as_ptr()) });
            let log = RefCell::new(Vec::new());
            record(form, &log, &[c"click", c"submit"]);
            assert_eq!(actions::focus(input), Status::Ok);
            let key = unsafe {
                events::add(
                    button,
                    c"click".as_ptr(),
                    Some(cancel),
                    std::ptr::null_mut(),
                )
            };
            press(page, input, "Enter");
            assert_eq!(*log.borrow(), ["click"]);
            assert_eq!(events::remove(button, key), Status::Ok);
            press(page, input, "Enter");
            assert_eq!(*log.borrow(), ["click", "click", "submit"]);
        },
    );
}

#[test]
fn programmatic_edits_are_silent_and_typing_commits_on_blur() {
    test_page(c"<input id=i value=original>", |page, doc| {
        let node = unsafe { find(doc, c"i".as_ptr()) };
        let log = RefCell::new(Vec::new());
        record(node, &log, &[c"focus", c"blur", c"input", c"change"]);
        assert_eq!(actions::focus(node), Status::Ok);
        assert_eq!(
            properties::set_value(node, Kind::Input, false, Ok("code")),
            Status::Ok
        );
        assert_eq!(actions::blur(node), Status::Ok);
        assert!(page.poll(None));
        assert_eq!(*log.borrow(), ["focus", "blur"]);
        log.borrow_mut().clear();
        assert_eq!(actions::focus(node), Status::Ok);
        assert_eq!(selection::select_all(node), Status::Ok);
        input(page, node, false);
        assert_eq!(*log.borrow(), ["focus", "input"]);
        assert_eq!(actions::blur(node), Status::Ok);
        assert!(page.poll(None));
        assert_eq!(*log.borrow(), ["focus", "input", "change", "blur"]);
    });
}

#[test]
fn typing_without_listeners_dirties_the_live_value() {
    test_page(
        c"<form><input id=i value=initial><button type=reset id=r></button></form>",
        |page, doc| {
            let node = unsafe { find(doc, c"i".as_ptr()) };
            let reset = unsafe { find(doc, c"r".as_ptr()) };
            let value = || node.read(|_, n| Some(live_text(n).into_owned())).unwrap();
            assert_eq!(actions::focus(node), Status::Ok);
            assert_eq!(selection::select_all(node), Status::Ok);
            input(page, node, false);
            assert_eq!(
                properties::set_value(node, Kind::Input, true, Ok("later")),
                Status::Ok
            );
            assert_eq!(value(), "typed");
            click(page, reset);
            assert_eq!(value(), "later");
        },
    );
}

#[test]
fn read_only_prevents_edits_even_during_composition() {
    test_page(
        c"<textarea readonly id=t>unchanged</textarea>",
        |page, doc| {
            let node = unsafe { find(doc, c"t".as_ptr()) };
            assert_eq!(actions::focus(node), Status::Ok);
            assert_eq!(selection::select_all(node), Status::Ok);
            for composing in [false, true] {
                input(page, node, composing);
                let value = node.read(|_, n| Some(live_text(n).into_owned())).unwrap();
                assert_eq!(value, "unchanged");
            }
        },
    );
}

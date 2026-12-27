use super::*;
use blitz_dom::{QualName, local_name, ns};
use std::collections::HashSet;

#[unsafe(export_name = "KaonClassList_Contains")]
unsafe extern "C" fn contains(element: Element, token: *const c_char) -> c_int {
    element
        .read(|_, node| {
            let token = unsafe { utf8(token).ok()? };
            Some(
                node.element_data()?
                    .classes
                    .iter()
                    .any(|item| &**item == token),
            )
        })
        .unwrap_or(false)
        .into()
}

fn change(element: Element, token: Outcome<&str>, force: Option<bool>) -> (Status, bool) {
    let mut present = false;
    let status = element.edit(|dom, id, _| {
        let node = dom.get_node(id).unwrap();
        let data = node.element_data().ok_or(Status::InvalidNodeType)?;
        let token = token?;
        if token.is_empty() || token.bytes().any(|b| b.is_ascii_whitespace()) {
            return Err(Status::InvalidArgument);
        }

        let classes = &data.classes;
        let found = classes.iter().any(|item| &**item == token);
        present = force.unwrap_or(!found);
        if present == found {
            return Ok(());
        }

        // Serialize the ordered set once, even for duplicate tokens in markup.
        let mut seen = HashSet::new();
        let mut updated = String::new();
        for item in classes
            .iter()
            .filter(|&item| &**item != token && seen.insert(item))
            .map(|item| &**item)
            .chain(present.then_some(token))
        {
            if !updated.is_empty() {
                updated.push(' ');
            }
            updated.push_str(item);
        }
        // The mutator updates Blitz's class cache and invalidates matching styles.
        let name = QualName::new(None, ns!(), local_name!("class"));
        dom.mutate().set_attribute(id, name, &updated);
        Ok(())
    });
    (status, present)
}

#[unsafe(export_name = "KaonClassList_Add")]
unsafe extern "C" fn add(element: Element, token: *const c_char) -> Status {
    change(element, unsafe { utf8(token) }, Some(true)).0
}

#[unsafe(export_name = "KaonClassList_Remove")]
unsafe extern "C" fn remove(element: Element, token: *const c_char) -> Status {
    change(element, unsafe { utf8(token) }, Some(false)).0
}

#[unsafe(export_name = "KaonClassList_Toggle")]
unsafe extern "C" fn toggle(element: Element, token: *const c_char, present: *mut c_int) -> Status {
    let (status, result) = change(element, unsafe { utf8(token) }, None);
    if status == Status::Ok && !present.is_null() {
        unsafe { present.write(result.into()) };
    }
    status
}

#[test]
fn bubbled_checkbox_changes_restyle_the_row() {
    extern "C" fn on_change(_: &events::Event, user: *mut c_void) {
        let row = unsafe { *user.cast::<Element>() };
        unsafe { toggle(row, c"completed".as_ptr(), std::ptr::null_mut()) };
    }

    let app = create();
    let html = c"<!doctype html><style>li {display:block} li.completed {display:none}</style>
        <ul id=list><li id=row><input type=checkbox id=box></li></ul>";
    let window = unsafe { create_window(app, c"Test".as_ptr(), html.as_ptr()) };
    let mut page = page::Page::for_test(window);
    let [list, row, checkbox] = [c"list", c"row", c"box"]
        .map(|id| unsafe { element::find(get_document(window), id.as_ptr()) });
    let listener = unsafe {
        events::add(
            list,
            c"change".as_ptr(),
            Some(on_change),
            (&raw const row).cast_mut().cast(),
        )
    };
    let display = || {
        row.read(|dom, n| Some(dom.resolved_style_value(n.id, "display")))
            .unwrap()
    };
    page.inner_mut().resolve_at_frame_time();
    assert_eq!(display(), "block");
    page::click(&mut page, checkbox);
    page.inner_mut().resolve_at_frame_time();
    assert_eq!(display(), "none");
    page::click(&mut page, checkbox);
    page.inner_mut().resolve_at_frame_time();
    assert_eq!(display(), "block");
    assert_eq!(events::remove(list, listener), Status::Ok);
    drop(page);
    assert_eq!(destroy_app(app), Status::Ok);
}

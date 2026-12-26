use anyrender_vello::VelloWindowRenderer;
use blitz_dom::{BaseDocument, DocGuard, DocGuardMut, Document, EventDriver, EventHandler, NodeId};
use blitz_html::HtmlDocument;
use blitz_shell::{BlitzApplication, BlitzShellProxy, WindowConfig, create_default_event_loop};
use blitz_traits::events::{DomEvent, DomEventData, EventState, UiEvent};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::task::Context;
use winit_core::window::WindowAttributes;

type Click = extern "C" fn(*mut BaseDocument, *const c_char, *mut c_void);

#[derive(Clone, Copy)]
struct Handler {
    click: Option<Click>,
    user: *mut c_void,
}

impl Handler {
    fn dispatch_click(&self, doc: &mut BaseDocument, chain: &[NodeId]) {
        let Some(click) = self.click else { return };
        // Copy the id before calling C. The callback may remove the target.
        let id = chain.iter().find_map(|&node| {
            let id = doc.get_node(node)?.element_data()?.id.as_ref()?;
            CString::new(id.to_string())
                .ok()
                .filter(|s| !s.as_bytes().is_empty())
        });
        if let Some(id) = id {
            click(doc, id.as_ptr(), self.user);
        }
    }
}

impl EventHandler for Handler {
    fn handle_event(
        &mut self,
        chain: &[NodeId],
        event: &mut DomEvent,
        doc: &mut dyn Document,
        _: &mut EventState,
    ) {
        if matches!(&event.data, DomEventData::Click(_)) {
            self.dispatch_click(&mut doc.inner_mut(), chain);
        }
    }
}

struct Page {
    dom: BaseDocument,
    handler: Handler,
}

impl Document for Page {
    fn inner(&self) -> DocGuard<'_> {
        DocGuard::Ref(&self.dom)
    }

    fn inner_mut(&mut self) -> DocGuardMut<'_> {
        DocGuardMut::Ref(&mut self.dom)
    }

    fn handle_ui_event(&mut self, event: UiEvent) {
        EventDriver::new(&mut self.dom, self.handler).handle_ui_event(event);
    }

    fn poll(&mut self, _: Option<Context<'_>>) -> bool {
        if !self.dom.has_pending_events() {
            return false;
        }
        EventDriver::new(&mut self.dom, self.handler).flush_pending_events();
        true
    }
}

// The C caller supplies valid, NUL-terminated buffers for the duration of the call.
unsafe fn utf8<'a>(ptr: *const c_char) -> Option<&'a str> {
    if ptr.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().ok()
}

#[unsafe(export_name = "KaonDocument_SetText")]
unsafe extern "C" fn kaon_set_text(
    doc: *mut BaseDocument,
    id: *const c_char,
    text: *const c_char,
) -> c_int {
    // Keep panics inside Rust. The C boundary only receives a status code.
    catch_unwind(AssertUnwindSafe(|| {
        // The only source of a document handle is a synchronous callback.
        let (doc, id, text) = unsafe { (doc.as_mut()?, utf8(id)?, utf8(text)?) };
        let element = doc.get_element_by_id(id)?;
        let mut edit = doc.mutate();
        edit.remove_and_drop_all_children(element);
        if !text.is_empty() {
            let child = edit.create_text_node(text);
            edit.append_children(element, &[child]);
        }
        Some(())
    }))
    .ok()
    .flatten()
    .map_or(1, |_| 0)
}

#[unsafe(export_name = "Kaon_Run")]
unsafe extern "C" fn kaon_run(
    title: *const c_char,
    html: *const c_char,
    click: Option<Click>,
    user: *mut c_void,
) -> c_int {
    catch_unwind(|| {
        let (title, html) = unsafe { (utf8(title)?, utf8(html)?) };
        let event_loop = create_default_event_loop();
        let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
        let mut app = BlitzApplication::new(proxy, receiver);
        let page = Page {
            dom: HtmlDocument::from_html(html, Default::default()).into_inner(),
            handler: Handler { click, user },
        };
        app.add_window(WindowConfig::with_attributes(
            Box::new(page),
            VelloWindowRenderer::new(),
            WindowAttributes::default().with_title(title.to_owned()),
        ));
        event_loop.run_app(Box::new(app)).ok()
    })
    .ok()
    .flatten()
    .map_or(1, |_| 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_click_updates_live_dom() {
        extern "C" fn update(doc: *mut BaseDocument, id: *const c_char, result: *mut c_void) {
            unsafe { *result.cast::<c_int>() = kaon_set_text(doc, id, c"1 < 2".as_ptr()) };
        }
        let mut dom = HtmlDocument::from_html(
            "<button id='counter'><span>0</span></button>",
            Default::default(),
        )
        .into_inner();
        let target = dom.query_selector("span").unwrap().unwrap();
        let chain = dom.node_chain(target);
        let mut result: c_int = -1;
        let handler = Handler {
            click: Some(update),
            user: (&raw mut result).cast(),
        };
        handler.dispatch_click(&mut dom, &chain);
        assert_eq!(result, 0);
        let button = dom.get_element_by_id("counter").unwrap();
        assert_eq!(dom.get_node(button).unwrap().text_content(), "1 < 2");
        assert_ne!(
            unsafe { kaon_set_text(&mut dom, c"missing".as_ptr(), c"".as_ptr()) },
            0
        );
    }
}

use super::*;
use blitz_dom::{Point, local_name};
use blitz_traits::{net::Url, shell::Viewport};
use std::ffi::CString;
use std::sync::Arc;

type LinkCallback = extern "C" fn(Handle, *const c_char, *mut c_void) -> c_int;

#[derive(Clone)]
struct Entry {
    url: Url,
    // In-memory pages keep their source. File and app pages are re-read on
    // reload and history traversal. No entry owns a DOM or listener.
    html: Option<Arc<str>>,
    family: Handle,
    scroll: Option<Point<f64>>,
}

impl Entry {
    fn new(url: Url, html: Option<Arc<str>>) -> Self {
        Self {
            url,
            html,
            family: Handle::new(),
            scroll: None,
        }
    }

    fn parse(&self, app: Handle, viewport: Viewport) -> Outcome<(BaseDocument, DocumentState)> {
        let bytes;
        let source = match &self.html {
            Some(html) => html.as_ref(),
            None => {
                bytes = resources::load(app, &self.url).ok_or(Status::Error)?;
                std::str::from_utf8(&bytes).map_err(|_| Status::InvalidArgument)?
            }
        };
        let config = blitz_dom::DocumentConfig {
            viewport: Some(viewport),
            base_url: Some(self.url.to_string()),
            net_provider: Some(Arc::new(resources::LocalResources {
                app,
                allow_files: self.url.scheme() == "file",
            })),
            html_parser_provider: Some(Arc::new(blitz_html::HtmlProvider)),
            ..Default::default()
        };
        let mut dom =
            HtmlDocument::from_html(source.trim_start_matches('\u{feff}'), config).into_inner();
        let mut state = DocumentState::default();
        state.controls.initialize(&mut dom);
        let root = dom.root_element().id;
        styles::initialize(&mut dom, root);
        Ok((dom, state))
    }

    fn restore(&self, dom: &mut BaseDocument) {
        if self.scroll.is_some() || self.url.fragment().is_some() {
            dom.resolve_at_frame_time();
            if let Some(scroll) = self.scroll {
                dom.set_viewport_scroll(scroll);
            } else if let Some(fragment) = self.url.fragment() {
                dom.scroll_to_fragment(fragment);
            }
            dom.shell_provider.request_redraw();
        }
    }
}

pub(super) struct Navigation {
    entries: Vec<Entry>,
    index: usize,
    blank: bool,
    pub swap: bool,
    handler: Option<LinkCallback>,
    user: *mut c_void,
}

impl Navigation {
    pub fn initial(
        app: Handle,
        html: &str,
        viewport: Viewport,
    ) -> Outcome<(Self, BaseDocument, DocumentState)> {
        let entry = Entry::new(Url::parse("app:///").unwrap(), Some(Arc::from(html)));
        let (dom, state) = entry.parse(app, viewport)?;
        let navigation = Self {
            entries: vec![entry],
            index: 0,
            blank: matches!(html.trim(), "" | "<!doctype html>"),
            swap: false,
            handler: None,
            user: std::ptr::null_mut(),
        };
        Ok((navigation, dom, state))
    }

    fn current(&self) -> &Entry {
        &self.entries[self.index]
    }
}

enum Request {
    Load(Entry),
    Navigate(String),
    Traverse(isize),
    Reload,
}

fn local(url: &Url) -> bool {
    matches!(url.scheme(), "app" | "file") && !url.cannot_be_a_base()
}

fn navigate(window: Handle, request: Request) -> Outcome<()> {
    let (app_id, old_id, entry, target, same, viewport) = APP.with_borrow(|a| {
        let w = a.windows.get(&window).ok_or(Status::InvalidHandle)?;
        if a.life.pending.contains(&window) || a.phase == Phase::Quitting {
            return Err(Status::InvalidState);
        }
        let nav = &w.navigation;
        let current = nav.current();
        let mut target = None;
        let reload = matches!(request, Request::Reload);
        let entry = match request {
            Request::Load(entry) => entry,
            Request::Navigate(href) => {
                let url = w
                    .dom
                    .borrow()
                    .base_url()
                    .join(&href)
                    .map_err(|_| Status::InvalidArgument)?;
                if url.fragment().is_some()
                    && current.url[..url::Position::AfterQuery] == url[..url::Position::AfterQuery]
                {
                    Entry {
                        url,
                        scroll: None,
                        ..current.clone()
                    }
                } else {
                    Entry::new(url, None)
                }
            }
            Request::Traverse(delta) => {
                let index = nav
                    .index
                    .checked_add_signed(delta)
                    .ok_or(Status::InvalidState)?;
                target = Some(index);
                nav.entries.get(index).ok_or(Status::InvalidState)?.clone()
            }
            Request::Reload => {
                target = Some(nav.index);
                let mut entry = current.clone();
                entry.scroll = Some(w.dom.borrow().viewport_scroll());
                entry
            }
        };
        if !local(&entry.url) {
            return Err(Status::InvalidArgument);
        }
        let same = !reload && current.family == entry.family;
        let viewport = w.dom.borrow().viewport().clone();
        Ok((a.id, w.document, entry, target, same, viewport))
    })?;
    // Parse first. A failed read or malformed URL must leave both the current
    // document and forward history untouched.
    let replacement = if same {
        None
    } else {
        Some(entry.parse(app_id, viewport)?)
    };
    let (retired, doc_id, dom) = APP.with_borrow_mut(|a| {
        let w = a.windows.get_mut(&window).ok_or(Status::InvalidHandle)?;
        if w.document != old_id {
            return Err(Status::InvalidState);
        }
        let nav = &mut w.navigation;
        nav.entries[nav.index].scroll = Some(w.dom.borrow().viewport_scroll());
        if let Some(index) = target {
            nav.index = index;
        } else if nav.blank {
            nav.entries[nav.index] = entry.clone();
        } else {
            nav.entries.truncate(nav.index + 1);
            nav.entries.push(entry.clone());
            nav.index += 1;
        }
        nav.blank = false;
        let retired = if let Some((dom, state)) = replacement {
            w.document = Handle::new();
            nav.swap = w.view.native.is_some();
            let old_dom = std::mem::replace(&mut w.dom, Rc::new(RefCell::new(dom)));
            Some((old_dom, std::mem::replace(&mut w.state, state)))
        } else {
            None
        };
        Ok((retired, w.document, w.dom.clone()))
    })?;
    drop(retired);
    if !same && get_document(window) == doc_id {
        lifecycle::notify(lifecycle::Event::DocumentLoaded, window);
    }
    if get_document(window) == doc_id {
        entry.restore(&mut dom.borrow_mut());
    }
    post::wake(app_id);
    Ok(())
}

#[unsafe(export_name = "KaonWindow_LoadHtml")]
unsafe extern "C" fn load_html(window: Handle, html: *const c_char, base: *const c_char) -> Status {
    status(|| {
        let html = unsafe { utf8(html)? };
        let base = if base.is_null() {
            "app:///"
        } else {
            unsafe { utf8(base)? }
        };
        let url = Url::parse(base).map_err(|_| Status::InvalidArgument)?;
        navigate(
            window,
            Request::Load(Entry::new(url, Some(Arc::from(html)))),
        )
    })
}

#[unsafe(export_name = "KaonWindow_LoadFile")]
unsafe extern "C" fn load_file(window: Handle, path: *const c_char) -> Status {
    status(|| {
        let path =
            std::path::absolute(unsafe { utf8(path)? }).map_err(|_| Status::InvalidArgument)?;
        let url = Url::from_file_path(path).map_err(|_| Status::InvalidArgument)?;
        navigate(window, Request::Load(Entry::new(url, None)))
    })
}

#[unsafe(export_name = "KaonWindow_Navigate")]
unsafe extern "C" fn go(window: Handle, url: *const c_char) -> Status {
    status(|| navigate(window, Request::Navigate(unsafe { utf8(url)? }.to_owned())))
}

#[unsafe(export_name = "KaonWindow_Reload")]
extern "C" fn reload(window: Handle) -> Status {
    status(|| navigate(window, Request::Reload))
}
#[unsafe(export_name = "KaonWindow_GoBack")]
extern "C" fn back(window: Handle) -> Status {
    status(|| navigate(window, Request::Traverse(-1)))
}
#[unsafe(export_name = "KaonWindow_GoForward")]
extern "C" fn forward(window: Handle) -> Status {
    status(|| navigate(window, Request::Traverse(1)))
}

#[unsafe(export_name = "KaonWindow_CanGoBack")]
extern "C" fn can_back(window: Handle) -> c_int {
    boundary(|| {
        APP.with_borrow(|a| {
            a.windows
                .get(&window)
                .is_some_and(|w| w.navigation.index > 0) as c_int
        })
    })
}
#[unsafe(export_name = "KaonWindow_CanGoForward")]
extern "C" fn can_forward(window: Handle) -> c_int {
    boundary(|| {
        APP.with_borrow(|a| {
            a.windows
                .get(&window)
                .is_some_and(|w| w.navigation.index + 1 < w.navigation.entries.len())
                as c_int
        })
    })
}

#[unsafe(export_name = "KaonWindow_GetUrl")]
unsafe extern "C" fn get_url(window: Handle, buffer: *mut c_char, capacity: usize) -> usize {
    boundary(|| {
        APP.with_borrow(|a| unsafe {
            match a.windows.get(&window) {
                Some(w) => text::copy_value(w.navigation.current().url.as_str(), buffer, capacity),
                None => text::missing(buffer, capacity),
            }
        })
    })
}

#[unsafe(export_name = "KaonWindow_GetUrlAlloc")]
extern "C" fn alloc_url(window: Handle) -> *mut c_char {
    boundary(|| {
        APP.with_borrow(|a| {
            a.windows
                .get(&window)
                .map(|w| text::alloc_value(w.navigation.current().url.as_str()))
                .unwrap_or_default()
        })
    })
}

#[unsafe(export_name = "KaonWindow_SetLinkHandler")]
extern "C" fn handler(window: Handle, callback: Option<LinkCallback>, user: *mut c_void) -> Status {
    status(|| {
        APP.with_borrow_mut(|a| {
            let w = a.windows.get_mut(&window).ok_or(Status::InvalidHandle)?;
            w.navigation.handler = callback;
            w.navigation.user = user;
            Ok(())
        })
    })
}

pub(super) fn activate(window: Handle, document: Handle, chain: &[NodeId]) -> bool {
    let Some((url, handler, user, allow_file)) = APP.with_borrow(|a| {
        let w = a.windows.get(&window)?;
        if w.document != document || a.life.pending.contains(&window) {
            return None;
        }
        let dom = w.dom.borrow();
        let href = chain.iter().find_map(|&id| {
            let e = dom.get_node(id)?.element_data()?;
            if e.name.local != local_name!("a") {
                return None;
            }
            e.attr(local_name!("href"))
        })?;
        let url = dom.base_url().join(href).ok()?;
        Some((
            url,
            w.navigation.handler,
            w.navigation.user,
            w.navigation.current().url.scheme() == "file",
        ))
    }) else {
        return false;
    };
    if let Some(handler) = handler {
        let uri = CString::new(url.as_str()).unwrap();
        if handler(window, uri.as_ptr(), user) != 0 || get_document(window) != document {
            return true;
        }
    }
    match url.scheme() {
        "http" | "https" => desktop::open_browser(url.as_str()),
        "app" | "file" if allow_file || url.scheme() == "app" => {
            let _ = navigate(window, Request::Navigate(url.to_string()));
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log {
        links: Vec<String>,
        handled: bool,
    }

    extern "C" fn link(_: Handle, url: *const c_char, user: *mut c_void) -> c_int {
        let log = unsafe { &mut *user.cast::<Log>() };
        log.links.push(unsafe { utf8(url) }.unwrap().to_owned());
        log.handled.into()
    }

    extern "C" fn provider(path: *const c_char, out: *mut resources::Response, _: *mut c_void) {
        if unsafe { utf8(path) } == Ok("views/next.html") {
            let html = b"<main id=next>next</main>";
            unsafe { resources::set_bytes(out, html.as_ptr(), html.len()) };
        }
    }

    extern "C" fn cancel(event: &events::Event, _: *mut c_void) {
        events::prevent_default(event);
    }

    #[test]
    fn link_defaults_observe_cancellation_and_preserve_scroll() {
        let app = create();
        resources::set_provider(app, Some(provider), std::ptr::null_mut());
        let window = unsafe { create_window(app, c"Links".as_ptr(), c"".as_ptr()) };
        let html = c"<!doctype html><a href='next.html'><span id=text>next</span></a>
            <a href='#bottom' id=jump>jump</a><a href='https://example.com/help' id=help>help</a>
            <div style='height:1800px'></div><div id=bottom>bottom</div>";
        assert_eq!(
            unsafe { load_html(window, html.as_ptr(), c"app:///views/home.html".as_ptr()) },
            Status::Ok
        );
        let doc = get_document(window);
        let mut page = page::Page::for_test(window);
        let mut log = Log::default();
        handler(window, Some(link), (&raw mut log).cast());
        let [text, jump, help] =
            [c"text", c"jump", c"help"].map(|name| unsafe { element::find(doc, name.as_ptr()) });
        let listener =
            unsafe { events::add(text, c"click".as_ptr(), Some(cancel), std::ptr::null_mut()) };
        page::click(&mut page, text);
        assert!(log.links.is_empty());
        assert_eq!(events::remove(text, listener), Status::Ok);
        log.handled = true;
        page::click(&mut page, help);
        assert_eq!(log.links, ["https://example.com/help"]);
        assert_eq!(can_back(window), 0);
        log.handled = false;
        page::click(&mut page, jump);
        assert_eq!(log.links[1], "app:///views/home.html#bottom");
        assert_eq!(get_document(window).id, doc.id);
        let scroll = page.inner().viewport_scroll();
        assert!(scroll.y > 0.);
        page::click(&mut page, text);
        assert_eq!(log.links[2], "app:///views/next.html");
        assert_ne!(get_document(window).id, doc.id);
        assert_eq!(valid(text), 0);
        assert_eq!(back(window), Status::Ok);
        let restored = get_document(window);
        assert_eq!(
            restored.with_dom(|dom, _| Some(dom.viewport_scroll().y)),
            Some(scroll.y)
        );
        assert_eq!(back(window), Status::Ok);
        assert_eq!(get_document(window).id, restored.id);
        assert_eq!(
            restored.with_dom(|dom, _| Some(dom.viewport_scroll().y)),
            Some(0.)
        );
        drop(page);
        assert_eq!(destroy_app(app), Status::Ok);
    }
}

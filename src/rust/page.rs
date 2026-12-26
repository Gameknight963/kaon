use super::*;
#[cfg(test)]
use crate::element::find;

struct Clicks<'a>(&'a mut Vec<Vec<NodeId>>);

impl EventHandler for Clicks<'_> {
    fn handle_event(
        &mut self,
        chain: &[NodeId],
        event: &mut DomEvent,
        _: &mut dyn Document,
        _: &mut EventState,
    ) {
        if matches!(&event.data, DomEventData::Click(_)) {
            self.0.push(chain.to_vec());
        }
    }
}

struct Page {
    window: Handle,
    dom: Rc<RefCell<BaseDocument>>,
}

impl Drop for Page {
    fn drop(&mut self) {
        APP.with_borrow_mut(|app| {
            app.windows.remove(&self.window);
        });
    }
}

impl Page {
    // Dispatch after Blitz's default actions. Neither the registry nor the DOM
    // may be borrowed when C calls back into the node API.
    fn dispatch(&self, chain: &[NodeId]) {
        let listener = APP.with_borrow(|app| {
            if app.phase == Phase::Quitting {
                return None;
            }
            let window = app.windows.get(&self.window)?;
            chain.iter().find_map(|id| {
                let &(callback, user) = window.clicks.get(id)?;
                Some((
                    callback,
                    user,
                    Node {
                        document: window.document,
                        id: id.as_u64(),
                    },
                ))
            })
        });
        if let Some((callback, user, node)) = listener {
            callback(node, user);
        }
    }
}

#[test]
fn quit_queues_one_close_per_window_and_lets_the_callback_finish() {
    use blitz_traits::shell::ShellProvider;
    use std::sync::Arc;

    #[derive(Default)]
    struct Shell(AtomicU64);
    impl ShellProvider for Shell {
        fn request_window_close(&self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    struct State {
        app: Handle,
        calls: usize,
        results: Vec<Status>,
    }
    extern "C" fn on_click(node: Node, user: *mut c_void) {
        let state = unsafe { &mut *user.cast::<State>() };
        state.calls += 1;
        state.results.push(quit(state.app));
        state.results.push(quit(state.app));
        state.results.push(destroy_app(state.app));
        state
            .results
            .push(unsafe { text::set_text(node, c"Done".as_ptr()) });
    }

    let app = create();
    let mut state = State {
        app,
        calls: 0,
        results: vec![],
    };
    let pages = [0, 1].map(|_| {
        let window = unsafe {
            create_window(
                app,
                c"Test".as_ptr(),
                c"<button id='b'>Quit</button>".as_ptr(),
            )
        };
        let dom = APP.with_borrow(|a| a.windows[&window].dom.clone());
        let shell = Arc::new(Shell::default());
        dom.borrow_mut().set_shell_provider(shell.clone());
        let node = unsafe { find(get_document(window), c"b".as_ptr()) }.node;
        (Page { window, dom }, shell, node)
    });
    APP.with_borrow_mut(|a| a.phase = Phase::Running);
    let (page, _, button) = &pages[0];
    assert_eq!(
        set_click(*button, Some(on_click), (&raw mut state).cast()),
        Status::Ok
    );
    let chain = [NodeId::from_u64(button.id)];
    page.dispatch(&chain);
    page.dispatch(&chain);
    assert_eq!(state.calls, 1);
    assert_eq!(
        state.results,
        [Status::Ok, Status::Ok, Status::InvalidState, Status::Ok]
    );
    for (page, shell, node) in pages {
        assert_eq!(shell.0.load(Ordering::Relaxed), 1);
        assert_eq!(valid(node), 1);
        drop(page);
        assert_eq!(valid(node), 0);
    }
    APP.with_borrow_mut(|a| a.phase = Phase::Finished);
    assert_eq!(quit(app), Status::InvalidState);
    assert_eq!(destroy_app(app), Status::Ok);
}

#[test]
fn click_can_replace_its_target_and_close_invalidates_handles() {
    extern "C" fn update(node: Node, _: *mut c_void) {
        unsafe { text::set_text(node, c"1 < 2".as_ptr()) };
    }
    let app = create();
    let window = unsafe {
        create_window(
            app,
            c"Test".as_ptr(),
            c"<button id='b'><span id='s'>0</span></button>".as_ptr(),
        )
    };
    let doc = get_document(window);
    let button = unsafe { find(doc, c"b".as_ptr()) }.node;
    let span = unsafe { find(doc, c"s".as_ptr()) }.node;
    let page = Page {
        window,
        dom: APP.with_borrow(|a| a.windows[&window].dom.clone()),
    };
    assert_eq!(
        set_click(button, Some(update), std::ptr::null_mut()),
        Status::Ok
    );
    let chain = page.dom.borrow().node_chain(NodeId::from_u64(span.id));
    page.dispatch(&chain);
    assert_eq!(valid(span), 0);
    assert_eq!(
        page.dom
            .borrow()
            .get_node(NodeId::from_u64(button.id))
            .unwrap()
            .text_content(),
        "1 < 2"
    );
    drop(page);
    assert_eq!(valid(button), 0);
    assert_eq!(destroy_app(app), Status::Ok);
}

impl Document for Page {
    fn inner(&self) -> DocGuard<'_> {
        self.dom.inner()
    }
    fn inner_mut(&mut self) -> DocGuardMut<'_> {
        self.dom.inner_mut()
    }

    fn handle_ui_event(&mut self, event: UiEvent) {
        let mut pending = Vec::new();
        let mut driver = EventDriver::new(&mut self.dom, Clicks(&mut pending));
        driver.handle_ui_event(event);
        for chain in pending {
            self.dispatch(&chain);
        }
    }

    fn poll(&mut self, _: Option<Context<'_>>) -> bool {
        if !self.dom.borrow().has_pending_events() {
            return false;
        }
        let mut pending = Vec::new();
        let mut driver = EventDriver::new(&mut self.dom, Clicks(&mut pending));
        driver.flush_pending_events();
        for chain in pending {
            self.dispatch(&chain);
        }
        true
    }
}

#[unsafe(export_name = "KaonApplication_Run")]
extern "C" fn run(id: Handle) -> Status {
    status(|| {
        let windows = APP.with_borrow_mut(|app| {
            app.validate(id)?;
            if app.phase != Phase::Ready || app.windows.is_empty() {
                return Err(Status::InvalidState);
            }
            app.phase = Phase::Running;
            Ok(app
                .windows
                .iter()
                .map(|(&key, w)| (key, w.title.clone(), w.dom.clone()))
                .collect::<Vec<_>>())
        })?;
        let result = boundary(|| {
            let event_loop = create_default_event_loop();
            let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
            let mut app = BlitzApplication::new(proxy, receiver);
            for (window, title, dom) in windows {
                app.add_window(WindowConfig::with_attributes(
                    Box::new(Page { window, dom }),
                    VelloWindowRenderer::new(),
                    WindowAttributes::default().with_title(title),
                ));
            }
            event_loop.run_app(Box::new(app)).ok()
        });
        APP.with_borrow_mut(|app| {
            app.windows.clear();
            app.phase = Phase::Finished;
        });
        result.ok_or(Status::Error)
    })
}

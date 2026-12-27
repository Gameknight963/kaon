use super::*;
#[cfg(test)]
use crate::element::find;
use winit_core::application::ApplicationHandler;
use winit_core::event::WindowEvent;
use winit_core::event_loop::ActiveEventLoop;
use winit_core::window::WindowId;

pub(super) struct Page {
    window: Handle,
    dom: Rc<RefCell<BaseDocument>>,
}

impl Drop for Page {
    fn drop(&mut self) {
        let window = APP.with_borrow_mut(|app| {
            let window = app.windows.remove(&self.window);
            if app.windows.is_empty() && app.phase == Phase::Running {
                post::stop(app.id);
            }
            window
        });
        drop(window);
    }
}

impl Page {
    #[cfg(test)]
    pub(super) fn for_test(window: Handle) -> Self {
        Self {
            window,
            dom: APP.with_borrow(|a| a.windows[&window].dom.clone()),
        }
    }

    fn drive(&mut self, event: Option<UiEvent>) {
        let mut driver = EventDriver::new(&mut self.dom, events::Native(self.window));
        if let Some(event) = event {
            driver.handle_ui_event(event);
        } else {
            driver.flush_pending_events();
        }
        APP.with_borrow_mut(|app| {
            if let Some(window) = app.windows.get_mut(&self.window) {
                window.state.finish(&mut self.dom.borrow_mut());
            }
        });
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
    extern "C" fn on_click(event: &events::Event, user: *mut c_void) {
        let node = events::current_target(event);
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
    let mut pages = [0, 1].map(|_| {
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
        let node = unsafe { find(get_document(window), c"b".as_ptr()) };
        (Page { window, dom }, shell, node)
    });
    APP.with_borrow_mut(|a| a.phase = Phase::Running);
    let (page, _, button) = &mut pages[0];
    let listener = unsafe {
        events::add(
            *button,
            c"click".as_ptr(),
            Some(on_click),
            (&raw mut state).cast(),
        )
    };
    assert_ne!(listener.id, 0);
    click(page, *button);
    click(page, *button);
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
    extern "C" fn update(event: &events::Event, _: *mut c_void) {
        let node = events::current_target(event);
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
    let button = unsafe { find(doc, c"b".as_ptr()) };
    let span = unsafe { find(doc, c"s".as_ptr()) };
    let mut page = Page::for_test(window);
    let listener = unsafe {
        events::add(
            button,
            c"click".as_ptr(),
            Some(update),
            std::ptr::null_mut(),
        )
    };
    assert_ne!(listener.id, 0);
    click(&mut page, span);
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
        self.drive(Some(event));
    }

    fn poll(&mut self, _: Option<Context<'_>>) -> bool {
        if !self.dom.borrow().has_pending_events() {
            return false;
        }
        self.drive(None);
        true
    }
}

struct Shell {
    id: Handle,
    blitz: BlitzApplication<VelloWindowRenderer>,
}

impl ApplicationHandler for Shell {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.blitz.can_create_surfaces(event_loop);
        // Pre-Run callbacks can call Quit once Blitz has attached the windows.
        post::connect(self.id, &self.blitz.proxy);
    }

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.blitz.proxy_wake_up(event_loop);
        if !event_loop.exiting() && !self.blitz.windows.is_empty() {
            post::dispatch(self.id);
        }
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, id: WindowId, event: WindowEvent) {
        self.blitz.window_event(event_loop, id, event);
    }

    fn about_to_wait(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.blitz.about_to_wait(event_loop);
    }

    fn destroy_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.blitz.destroy_surfaces(event_loop);
    }

    fn resumed(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.blitz.resumed(event_loop);
    }

    fn suspended(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.blitz.suspended(event_loop);
    }

    #[cfg(target_os = "macos")]
    fn macos_handler(
        &mut self,
    ) -> Option<&mut dyn winit_core::application::macos::ApplicationHandlerExtMacOS> {
        self.blitz.macos_handler()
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
            event_loop.run_app(Box::new(Shell { id, blitz: app })).ok()
        });
        let remaining = APP.with_borrow_mut(|app| {
            app.phase = Phase::Finished;
            std::mem::take(&mut app.windows)
        });
        post::finish(id);
        drop(remaining);
        result.ok_or(Status::Error)
    })
}

#[cfg(test)]
pub(super) fn click(page: &mut Page, node: Node) {
    use blitz_traits::events::{
        BlitzPointerEvent, BlitzPointerId, EventDispatchSource, PointerCoords,
    };
    let data = BlitzPointerEvent {
        id: BlitzPointerId::mouse(),
        is_primary: true,
        coords: PointerCoords {
            client_x: 12.,
            client_y: 34.,
            page_x: 12.,
            page_y: 34.,
            screen_x: 12.,
            screen_y: 34.,
        },
        button: Default::default(),
        buttons: Default::default(),
        mods: Default::default(),
        details: Default::default(),
        element: Default::default(),
        active_pointers: Default::default(),
    };
    page.dom.borrow_mut().queue_event(DomEvent::new(
        NodeId::from_u64(node.id),
        DomEventData::Click(data),
        EventDispatchSource::UserAgent,
        blitz_traits::time::Timestamp::ZERO,
    ));
    assert!(page.poll(None));
}

#[test]
fn prevent_default_blocks_checkbox_toggle() {
    extern "C" fn cancel(event: &events::Event, user: *mut c_void) {
        unsafe { *user.cast::<f32>() = events::client_x(event) };
        events::prevent_default(event);
    }
    let app = create();
    let window = unsafe {
        create_window(
            app,
            c"Test".as_ptr(),
            c"<input type='checkbox' id='box'>".as_ptr(),
        )
    };
    let mut page = Page::for_test(window);
    let node = unsafe { find(get_document(window), c"box".as_ptr()) };
    let checked = || {
        node.read(|_, n| n.element_data()?.checkbox_input_checked())
            .unwrap()
    };
    let mut x = 0f32;
    let listener =
        unsafe { events::add(node, c"click".as_ptr(), Some(cancel), (&raw mut x).cast()) };
    click(&mut page, node);
    assert_eq!(x, 12.);
    assert!(!checked());
    assert_eq!(events::remove(node, listener), Status::Ok);
    click(&mut page, node);
    assert!(checked());
    drop(page);
    assert_eq!(destroy_app(app), Status::Ok);
}

use super::*;
#[cfg(test)]
use crate::element::find;
use winit_core::application::ApplicationHandler;
use winit_core::event::{ButtonSource, ElementState, MouseButton, WindowEvent};
use winit_core::event_loop::ActiveEventLoop;
use winit_core::window::WindowId;

pub(super) struct Page {
    window: Handle,
    dom: Rc<RefCell<BaseDocument>>,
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
            if let Some(window) = app.windows.get_mut(&self.window)
                && Rc::ptr_eq(&self.dom, &window.dom)
            {
                window.state.finish(&mut self.dom.borrow_mut());
            }
        });
    }
}

#[test]
fn quit_queues_one_close_per_window_and_lets_the_callback_finish() {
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
        let node = unsafe { find(get_document(window), c"b".as_ptr()) };
        (Page { window, dom }, window, node)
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
    assert_eq!(APP.with_borrow(|a| a.life.pending.len()), 2);
    for (_, id, node) in &pages {
        assert!(APP.with_borrow(|a| a.life.pending.contains(id)));
        assert_eq!(valid(*node), 1);
    }
    lifecycle::drain(|_| {});
    for (_, _, node) in pages {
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
    assert_eq!(valid(span), 1);
    assert_eq!(parent(span).document.id, 0);
    assert_eq!(
        page.dom
            .borrow()
            .get_node(NodeId::from_u64(button.id))
            .unwrap()
            .text_content(),
        "1 < 2"
    );
    assert_eq!(lifecycle::close(window), Status::Ok);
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
    handles: HashMap<WindowId, Handle>,
    blitz: BlitzApplication<VelloWindowRenderer>,
}

impl Shell {
    fn sync(&mut self, event_loop: &dyn ActiveEventLoop) {
        lifecycle::drain(|key| {
            if let Some((&id, _)) = self.handles.iter().find(|(_, handle)| **handle == key) {
                self.handles.remove(&id);
                self.blitz.windows.remove(&id);
            }
        });
        if APP.with_borrow(|a| a.phase == Phase::Quitting && a.windows.is_empty()) {
            event_loop.exit();
            return;
        }
        let pending = APP.with_borrow(|app| {
            lifecycle::ordered(app)
                .into_iter()
                .filter(|key| {
                    let view = &app.windows[key].view;
                    view.visible && view.native.is_none() && !app.life.pending.contains(key)
                })
                .collect::<Vec<_>>()
        });
        for window in pending {
            let (settings, dom) = APP.with_borrow(|a| {
                let w = &a.windows[&window];
                (w.settings.clone(), w.dom.clone())
            });
            let config = WindowConfig::with_attributes(
                Box::new(Page { window, dom }),
                settings.renderer(),
                settings.attributes.clone(),
            );
            let mut view = blitz_shell::View::init(config, event_loop, &self.blitz.proxy);
            view.resume();
            settings.apply(view.window.as_ref());
            APP.with_borrow_mut(|a| {
                a.windows.get_mut(&window).unwrap().view.native = Some(view.window.clone());
            });
            self.handles.insert(view.window_id(), window);
            self.blitz.windows.insert(view.window_id(), view);
        }
        for (&id, &window) in &self.handles {
            let (next, renderer) = APP.with_borrow_mut(|a| {
                let w = a.windows.get_mut(&window).unwrap();
                (
                    std::mem::take(&mut w.navigation.swap).then(|| w.dom.clone()),
                    std::mem::take(&mut w.view.reset_renderer).then(|| w.settings.renderer()),
                )
            });
            let Some(view) = self.blitz.windows.get_mut(&id) else {
                continue;
            };
            if let Some(dom) = next {
                view.replace_document(Box::new(Page { window, dom }), false);
            }
            if let Some(renderer) = renderer {
                view.suspend();
                view.renderer = renderer;
                view.resume();
            }
        }
        desktop::sync_owners();
    }
}

impl ApplicationHandler for Shell {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.blitz.can_create_surfaces(event_loop);
        self.sync(event_loop);
        // Pre-Run callbacks can call Quit once Blitz has attached the windows.
        post::connect(self.id, &self.blitz.proxy);
    }

    fn proxy_wake_up(&mut self, event_loop: &dyn ActiveEventLoop) {
        while let Ok(event) = self.blitz.event_queue.try_recv() {
            if let blitz_shell::BlitzShellEvent::CloseWindow { window_id } = event {
                if let Some(&id) = self.handles.get(&window_id) {
                    lifecycle::close(id);
                }
            } else {
                self.blitz.handle_blitz_shell_event(event_loop, event);
            }
        }
        self.sync(event_loop);
        if !event_loop.exiting() {
            post::dispatch(self.id);
            self.sync(event_loop);
        }
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(&key) = self.handles.get(&id) else {
            return;
        };
        if APP.with_borrow(|a| a.disabled(key))
            && !matches!(
                event,
                WindowEvent::RedrawRequested
                    | WindowEvent::SurfaceResized(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::Moved(_)
                    | WindowEvent::Focused(_)
            )
        {
            return;
        }
        if let WindowEvent::PointerButton {
            state: ElementState::Pressed,
            button: ButtonSource::Mouse(MouseButton::Left),
            position,
            primary: true,
            ..
        } = &event
            && let Some(view) = self.blitz.windows.get(&id)
        {
            let point = view.pointer_coords(*position);
            let drag = styles::drag_region(&view.doc.inner(), point.client_x, point.client_y);
            if drag && view.window.drag_window().is_ok() {
                return;
            }
        }
        if matches!(event, WindowEvent::CloseRequested) {
            lifecycle::close(key);
        } else {
            self.blitz.window_event(event_loop, id, event);
        }
        self.sync(event_loop);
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
    run_main(id, Handle::default())
}

#[unsafe(export_name = "KaonApplication_RunWithMainWindow")]
extern "C" fn run_main(id: Handle, main: Handle) -> Status {
    status(|| {
        APP.with_borrow_mut(|app| {
            app.validate(id)?;
            if app.phase != Phase::Ready || app.life.checking {
                return Err(Status::InvalidState);
            }
            if main.id != 0 {
                app.windows
                    .get_mut(&main)
                    .ok_or(Status::InvalidHandle)?
                    .view
                    .visible = true;
            }
            app.life.main = main;
            app.phase = Phase::Running;
            Ok(())
        })?;
        let result = boundary(|| {
            let event_loop = create_default_event_loop();
            let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
            let blitz = BlitzApplication::new(proxy, receiver);
            event_loop
                .run_app(Box::new(Shell {
                    id,
                    blitz,
                    handles: HashMap::new(),
                }))
                .ok()
        });
        APP.with_borrow_mut(|app| {
            app.phase = Phase::Finished;
            app.life.pending = lifecycle::ordered(app);
        });
        post::finish(id);
        lifecycle::drain(|_| {});
        lifecycle::notify(lifecycle::Event::Exited, Handle::default());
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

use super::*;
use std::sync::Arc;

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) enum Event {
    Quitting,
    Closing,
    Closed,
    Exited,
    Hidden,
}

type Callback = extern "C" fn(Event, Handle, *mut c_void) -> c_int;

#[derive(Default)]
pub(super) struct Lifecycle {
    callback: Option<Callback>,
    user: *mut c_void,
    pub main: Handle,
    pub pending: Vec<Handle>,
    pub checking: bool,
    force: bool,
}

#[derive(Default)]
pub(super) struct Presentation {
    pub visible: bool,
    pub native: Option<Arc<dyn blitz_shell::Window>>,
}

#[unsafe(export_name = "KaonApplication_SetLifecycleHandler")]
extern "C" fn set_handler(id: Handle, callback: Option<Callback>, user: *mut c_void) -> Status {
    status(|| {
        APP.with_borrow_mut(|app| {
            app.validate(id)?;
            app.life.callback = callback;
            app.life.user = user;
            Ok(())
        })
    })
}

pub(super) fn notify(event: Event, window: Handle) -> bool {
    let (callback, user) = APP.with_borrow(|a| (a.life.callback, a.life.user));
    callback.is_some_and(|f| f(event, window, user) != 0)
}

pub(super) fn ordered(app: &Application) -> Vec<Handle> {
    let mut ids: Vec<Handle> = app.windows.keys().copied().collect();
    ids.sort_by_key(|id| id.id);
    ids
}

#[unsafe(export_name = "KaonApplication_GetWindowCount")]
extern "C" fn window_count(id: Handle) -> usize {
    boundary(|| {
        APP.with_borrow(|a| {
            if a.validate(id).is_ok() {
                a.windows.len()
            } else {
                0
            }
        })
    })
}

#[unsafe(export_name = "KaonApplication_GetWindow")]
extern "C" fn get_window(id: Handle, index: usize) -> Handle {
    boundary(|| {
        APP.with_borrow(|app| {
            if app.validate(id).is_err() {
                return Handle::default();
            }
            ordered(app).get(index).copied().unwrap_or_default()
        })
    })
}

impl Application {
    fn editable(&self, id: Handle) -> Outcome<()> {
        if !self.windows.contains_key(&id) {
            return Err(Status::InvalidHandle);
        }
        if self.life.checking || self.life.pending.contains(&id) || self.phase == Phase::Quitting {
            return Err(Status::InvalidState);
        }
        Ok(())
    }
}
#[unsafe(export_name = "KaonWindow_IsVisible")]
extern "C" fn visible(id: Handle) -> c_int {
    boundary(|| APP.with_borrow(|a| a.windows.get(&id).is_some_and(|w| w.view.visible) as c_int))
}

fn present(id: Handle, show: bool) -> Outcome<()> {
    let (native, hidden, app_id) = APP.with_borrow_mut(|app| {
        app.editable(id)?;
        let view = &mut app.windows.get_mut(&id).unwrap().view;
        let hidden = view.visible && !show;
        view.visible = show;
        Ok((view.native.clone(), hidden, app.id))
    })?;
    if let Some(native) = native {
        native.set_visible(show);
        if show {
            native.request_redraw();
        }
    }
    post::wake(app_id);
    if hidden {
        notify(Event::Hidden, id);
    }
    Ok(())
}

#[unsafe(export_name = "KaonWindow_Show")]
pub(super) extern "C" fn show(id: Handle) -> Status {
    status(|| present(id, true))
}

#[unsafe(export_name = "KaonWindow_Hide")]
extern "C" fn hide(id: Handle) -> Status {
    status(|| present(id, false))
}

// Ask every affected window before committing any close. The registry stays
// readable during callbacks, but ownership must not change beneath this snapshot.
fn request(app_id: Option<Handle>, root: Handle, force: bool) -> Outcome<()> {
    let transaction = APP.with_borrow_mut(|a| {
        if let Some(id) = app_id {
            a.validate(id)?;
            if a.phase == Phase::Quitting {
                return Ok(None);
            }
            if a.phase != Phase::Running {
                return Err(Status::InvalidState);
            }
        } else if !a.windows.contains_key(&root) {
            return Err(Status::InvalidHandle);
        } else if a.life.pending.contains(&root) {
            return Ok(None);
        }
        let quit = app_id.is_some() || a.life.main == root;
        if a.life.checking {
            a.life.force |= force && quit;
            return Ok(None);
        }
        let mut ids = ordered(a);
        ids.retain(|id| (quit || *id == root) && !a.life.pending.contains(id));
        a.life.checking = true;
        Ok(Some((a.id, quit, ids)))
    })?;
    let Some((id, quit, ids)) = transaction else {
        return Ok(());
    };
    let cancel = !force
        && ((quit && notify(Event::Quitting, Handle::default()))
            || ids.iter().any(|&key| notify(Event::Closing, key)));
    let escalate = APP.with_borrow_mut(|a| {
        a.life.checking = false;
        std::mem::take(&mut a.life.force)
    });
    if escalate && !quit {
        return request(Some(id), Handle::default(), true);
    }
    if cancel && !escalate {
        return Err(Status::DefaultPrevented);
    }
    let running = APP.with_borrow_mut(|a| {
        if quit {
            post::stop(id);
            a.phase = Phase::Quitting;
        }
        a.life.pending.extend(ids);
        a.phase != Phase::Ready
    });
    if running {
        post::wake(id);
    } else {
        drain(|_| {});
    }
    Ok(())
}

// Run only outside Blitz dispatch so documents stay usable through the
// callback that requested closure.
pub(super) fn drain(mut detach: impl FnMut(Handle)) {
    let ids = APP.with_borrow(|a| a.life.pending.clone());
    for key in ids {
        let window = APP.with_borrow_mut(|a| {
            a.life.pending.retain(|&item| item != key);
            a.windows.remove(&key)
        });
        if let Some(window) = window {
            detach(key);
            drop(window);
            notify(Event::Closed, key);
        }
    }
}

#[unsafe(export_name = "KaonApplication_Quit")]
pub(super) extern "C" fn quit(id: Handle) -> Status {
    status(|| request(Some(id), Handle::default(), false))
}

#[unsafe(export_name = "KaonApplication_ForceQuit")]
extern "C" fn force_quit(id: Handle) -> Status {
    status(|| request(Some(id), Handle::default(), true))
}

#[unsafe(export_name = "KaonWindow_Close")]
pub(super) extern "C" fn close(id: Handle) -> Status {
    status(|| request(None, id, false))
}

#[unsafe(export_name = "KaonWindow_Destroy")]
pub(super) extern "C" fn destroy_window(id: Handle) -> Status {
    status(|| request(None, id, true))
}

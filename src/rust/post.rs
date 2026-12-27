use super::*;
use std::sync::{LazyLock, Mutex, MutexGuard};

type Callback = extern "C" fn(*mut c_void);

struct Post {
    callback: Callback,
    user: *mut c_void,
    destroy: Option<Callback>,
}

// SAFETY: Post transfers the opaque user value to the UI thread. Only that
// thread removes posts and calls either function. Kaon never dereferences user.
unsafe impl Send for Post {}

impl Drop for Post {
    fn drop(&mut self) {
        if let Some(destroy) = self.destroy {
            destroy(self.user);
        }
    }
}

#[derive(Default)]
struct Queue {
    pending: Vec<Post>,
    proxy: Option<BlitzShellProxy>,
    closed: bool,
}

// The DOM and application stay thread-local. Workers only need the queue
// identified by the caller's handle, including before Run creates a proxy.
fn queues() -> MutexGuard<'static, HashMap<Handle, Queue>> {
    static QUEUES: LazyLock<Mutex<HashMap<Handle, Queue>>> = LazyLock::new(Mutex::default);
    QUEUES.lock().unwrap()
}

pub(super) fn register(id: Handle) {
    queues().insert(id, Queue::default());
}

pub(super) fn unregister(id: Handle) {
    // Cleanup may reenter Kaon. Drop posts outside the lock and APP borrow.
    let queue = queues().remove(&id);
    drop(queue);
}

pub(super) fn wake(id: Handle) {
    let proxy = queues().get(&id).and_then(|q| q.proxy.clone());
    if let Some(proxy) = proxy {
        proxy.wake_up();
    }
}

pub(super) fn connect(id: Handle, proxy: &BlitzShellProxy) {
    let wake = {
        let mut queues = queues();
        let queue = queues.get_mut(&id).unwrap();
        queue.proxy = Some(proxy.clone());
        !queue.pending.is_empty()
    };
    if wake {
        proxy.wake_up();
    }
}

// Stop accepting posts immediately. Release any remaining user data when
// Run unwinds, after the callback that requested shutdown has returned.
pub(super) fn stop(id: Handle) {
    queues().get_mut(&id).unwrap().closed = true;
}

pub(super) fn finish(id: Handle) {
    let pending = {
        let mut queues = queues();
        let queue = queues.get_mut(&id).unwrap();
        queue.closed = true;
        queue.proxy = None;
        std::mem::take(&mut queue.pending)
    };
    drop(pending);
}

pub(super) fn dispatch(id: Handle) {
    // A callback can post again. Take only the current batch so new work
    // gets a separate wake-up and cannot keep the loop inside this dispatch.
    let pending = {
        let mut queues = queues();
        let queue = queues.get_mut(&id).unwrap();
        if queue.closed {
            return;
        }
        std::mem::take(&mut queue.pending)
    };
    for post in pending {
        if APP.with_borrow(|app| app.phase != Phase::Running) {
            break;
        }
        (post.callback)(post.user);
    }
}

#[unsafe(export_name = "KaonApplication_Post")]
extern "C" fn post(id: Handle, callback: Option<Callback>, user: *mut c_void) -> Status {
    post_ex(id, callback, user, None)
}

#[unsafe(export_name = "KaonApplication_PostEx")]
extern "C" fn post_ex(
    id: Handle,
    callback: Option<Callback>,
    user: *mut c_void,
    destroy: Option<Callback>,
) -> Status {
    status(|| {
        let callback = callback.ok_or(Status::InvalidArgument)?;
        let wake = {
            let mut queues = queues();
            let queue = queues.get_mut(&id).ok_or(Status::InvalidHandle)?;
            if queue.closed {
                return Err(Status::InvalidState);
            }
            let wake = if queue.pending.is_empty() {
                queue.proxy.clone()
            } else {
                None
            };
            queue.pending.push(Post {
                callback,
                user,
                destroy,
            });
            wake
        };
        if let Some(proxy) = wake {
            // Ownership has transferred. A platform wake-up failure must
            // never report rejection and let the caller free user twice.
            boundary(|| proxy.wake_up());
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::ptr::null_mut;
    use std::sync::Barrier;
    use std::thread;

    // Counting on the UI thread also catches callbacks or cleanup mistakenly
    // invoked on a worker.
    thread_local! {
        static CALLS: Cell<usize> = const { Cell::new(0) };
        static RELEASES: Cell<usize> = const { Cell::new(0) };
    }

    extern "C" fn count(_: *mut c_void) {
        CALLS.set(CALLS.get() + 1);
    }

    extern "C" fn release(_: *mut c_void) {
        RELEASES.set(RELEASES.get() + 1);
    }

    #[test]
    fn posting_during_dispatch_waits_for_the_next_batch() {
        extern "C" fn again(user: *mut c_void) {
            let id = APP.with_borrow(|app| app.id);
            post(id, Some(count), user);
        }

        let id = create();
        assert_eq!(
            post_ex(id, None, null_mut(), Some(release)),
            Status::InvalidArgument
        );
        assert_eq!(
            post_ex(id, Some(again), null_mut(), Some(release)),
            Status::Ok
        );
        APP.with_borrow_mut(|app| app.phase = Phase::Running);
        dispatch(id);
        assert_eq!((CALLS.get(), RELEASES.take()), (0, 1));
        dispatch(id);
        assert_eq!(CALLS.take(), 1);
        APP.with_borrow_mut(|app| app.phase = Phase::Finished);
        assert_eq!(destroy_app(id), Status::Ok);
    }

    #[test]
    fn shutdown_releases_only_accepted_work_on_the_ui_thread() {
        let id = create();
        let submit = || post_ex(id, Some(count), null_mut(), Some(release));
        thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..100 {
                        assert_eq!(submit(), Status::Ok);
                    }
                });
            }
        });
        APP.with_borrow_mut(|app| app.phase = Phase::Running);
        dispatch(id);
        assert_eq!((CALLS.get(), RELEASES.get()), (400, 400));

        assert_eq!(submit(), Status::Ok);
        let barrier = Barrier::new(5);
        let race = || {
            barrier.wait();
            let mut accepted = 0;
            for _ in 0..100 {
                match submit() {
                    Status::Ok => accepted += 1,
                    Status::InvalidState => break,
                    _ => panic!("unexpected post result"),
                }
            }
            accepted
        };
        let accepted: usize = thread::scope(|scope| {
            let workers: Vec<_> = (0..4).map(|_| scope.spawn(race)).collect();
            barrier.wait();
            assert_eq!(quit(id), Status::Ok);
            workers.into_iter().map(|w| w.join().unwrap()).sum()
        });
        assert_eq!(submit(), Status::InvalidState);
        APP.with_borrow_mut(|app| app.phase = Phase::Finished);
        finish(id);
        assert_eq!(destroy_app(id), Status::Ok);
        assert_eq!(submit(), Status::InvalidHandle);
        assert_eq!((CALLS.take(), RELEASES.take()), (400, 401 + accepted));
    }
}

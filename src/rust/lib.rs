use anyrender_vello::VelloWindowRenderer;
use blitz_dom::{BaseDocument, DocGuard, DocGuardMut, Document, EventDriver, EventHandler, NodeId};
use blitz_html::HtmlDocument;
use blitz_shell::{BlitzApplication, BlitzShellProxy, WindowConfig, create_default_event_loop};
use blitz_traits::events::{DomEvent, DomEventData, EventState, UiEvent};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Context;
use winit_core::window::WindowAttributes;

#[repr(C)]
#[derive(Copy, Clone, Default, PartialEq, Eq, Hash)]
struct Handle {
    id: u64,
}

impl Handle {
    // Never recycle an owner's identity, even across threads or application lifetimes.
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self {
            id: NEXT
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
                .unwrap(),
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct Node {
    document: Handle,
    id: u64,
}

#[repr(C)]
#[derive(Debug, PartialEq, Eq, Default)]
enum Status {
    Ok,
    InvalidHandle,
    InvalidArgument,
    InvalidState,
    #[default]
    Error,
    InvalidNodeType,
    DefaultPrevented,
}
type Outcome<T> = Result<T, Status>;

fn boundary<T: Default>(f: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_default()
}

fn status(f: impl FnOnce() -> Outcome<()>) -> Status {
    boundary(|| f().err().unwrap_or(Status::Ok))
}

// Caller guarantees a readable NUL-terminated buffer for the duration of the call.
unsafe fn utf8<'a>(ptr: *const c_char) -> Outcome<&'a str> {
    if ptr.is_null() {
        return Err(Status::InvalidArgument);
    }
    unsafe { CStr::from_ptr(ptr) }
        .to_str()
        .map_err(|_| Status::InvalidArgument)
}

// Allocate and release C-owned results in the same runtime, even if the
// host uses a different CRT.
unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

fn allocate<T>(count: usize) -> *mut T {
    match count.checked_mul(size_of::<T>()) {
        Some(bytes) if bytes > 0 && bytes <= isize::MAX as usize => unsafe { malloc(bytes).cast() },
        _ => std::ptr::null_mut(),
    }
}

#[unsafe(export_name = "Kaon_Free")]
unsafe extern "C" fn kaon_free(buffer: *mut c_void) {
    unsafe { free(buffer) }
}

use events::DocumentState;

struct Window {
    title: String,
    document: Handle,
    dom: Rc<RefCell<BaseDocument>>,
    state: DocumentState,
}

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Ready,
    Running,
    Quitting,
    Finished,
}

#[derive(Default)]
struct Application {
    id: Handle,
    windows: HashMap<Handle, Window>,
    phase: Phase,
}

thread_local! {
    static APP: RefCell<Application> = RefCell::default();
}

impl Drop for Application {
    fn drop(&mut self) {
        // A UI thread can exit without explicitly destroying its application.
        if self.id.id != 0 {
            post::unregister(self.id);
        }
    }
}

impl Application {
    fn validate(&self, id: Handle) -> Outcome<()> {
        if id.id == 0 || self.id != id {
            return Err(Status::InvalidHandle);
        }
        Ok(())
    }

    fn check_idle(&self, id: Handle) -> Outcome<()> {
        self.validate(id)?;
        if matches!(self.phase, Phase::Running | Phase::Quitting) {
            return Err(Status::InvalidState);
        }
        Ok(())
    }

    fn document(&mut self, id: Handle) -> Outcome<&mut Window> {
        self.windows
            .values_mut()
            .find(|w| w.document == id)
            .ok_or(Status::InvalidHandle)
    }
}

#[unsafe(export_name = "KaonApplication_Create")]
extern "C" fn create() -> Handle {
    boundary(|| {
        APP.with_borrow_mut(|app| {
            if app.id.id != 0 || app.phase != Phase::Ready {
                return Handle::default();
            }
            app.id = Handle::new();
            post::register(app.id);
            app.id
        })
    })
}

#[unsafe(export_name = "KaonApplication_Quit")]
extern "C" fn quit(id: Handle) -> Status {
    status(|| {
        APP.with_borrow_mut(|app| {
            app.validate(id)?;
            match app.phase {
                Phase::Quitting => return Ok(()),
                Phase::Ready | Phase::Finished => return Err(Status::InvalidState),
                Phase::Running => {}
            }
            post::stop(id);
            // Blitz queues CloseWindow and exits when it processes the last one.
            // Page::drop releases the handles after dispatch has unwound.
            for window in app.windows.values() {
                window.dom.borrow().shell_provider.request_window_close();
            }
            app.phase = Phase::Quitting;
            Ok(())
        })
    })
}

#[unsafe(export_name = "KaonApplication_Destroy")]
extern "C" fn destroy_app(id: Handle) -> Status {
    status(|| {
        // Destructors can call Kaon. Release ownership before invoking them.
        let windows = APP.with_borrow_mut(|app| {
            app.check_idle(id)?;
            app.id = Handle::default();
            Ok(std::mem::take(&mut app.windows))
        })?;
        post::unregister(id);
        drop(windows);
        Ok(())
    })
}

#[unsafe(export_name = "KaonWindow_Create")]
unsafe extern "C" fn create_window(
    app_id: Handle,
    title: *const c_char,
    html: *const c_char,
) -> Handle {
    boundary(|| {
        APP.with_borrow_mut(|app| {
            if app.validate(app_id).is_err() || app.phase != Phase::Ready {
                return Handle::default();
            }
            let (Ok(title), Ok(html)) = (unsafe { utf8(title) }, unsafe { utf8(html) }) else {
                return Handle::default();
            };
            let mut dom = HtmlDocument::from_html(html, Default::default()).into_inner();
            let mut state = DocumentState::default();
            state.controls.initialize(&mut dom);
            let id = Handle::new();
            app.windows.insert(
                id,
                Window {
                    title: title.to_owned(),
                    document: Handle::new(),
                    dom: Rc::new(RefCell::new(dom)),
                    state,
                },
            );
            id
        })
    })
}

#[unsafe(export_name = "KaonWindow_Destroy")]
extern "C" fn destroy_window(id: Handle) -> Status {
    status(|| {
        APP.with_borrow_mut(|app| {
            if matches!(app.phase, Phase::Running | Phase::Quitting) {
                return Err(Status::InvalidState);
            }
            app.windows.remove(&id).ok_or(Status::InvalidHandle)
        })
        .map(drop)
    })
}

#[unsafe(export_name = "KaonWindow_GetDocument")]
extern "C" fn get_document(id: Handle) -> Handle {
    boundary(|| APP.with_borrow(|app| app.windows.get(&id).map(|w| w.document).unwrap_or_default()))
}

type Element = Node;

#[repr(C)]
#[derive(Default, PartialEq)]
enum NodeType {
    #[default]
    Invalid = 0,
    Element = 1,
    Text = 3,
}

impl Handle {
    fn with_dom<T>(
        self,
        f: impl FnOnce(&mut BaseDocument, &DocumentState) -> Option<T>,
    ) -> Option<T> {
        boundary(|| {
            APP.with_borrow_mut(|app| {
                let window = app.document(self).ok()?;
                let mut dom = window.dom.try_borrow_mut().ok()?;
                f(&mut dom, &window.state)
            })
        })
    }

    fn node(self, id: NodeId) -> Node {
        Node {
            document: self,
            id: id.as_u64(),
        }
    }
}

impl Node {
    fn resolve(self, dom: &BaseDocument, state: &DocumentState) -> Outcome<NodeId> {
        let id = NodeId::from_u64(self.id);
        dom.get_node(id)
            .filter(|n| state.live(id) && (n.is_element() || n.is_text_node()))
            .ok_or(Status::InvalidHandle)?;
        Ok(id)
    }

    fn read<T>(self, f: impl FnOnce(&BaseDocument, &blitz_dom::Node) -> Option<T>) -> Option<T> {
        self.document.with_dom(|dom, state| {
            let id = self.resolve(dom, state).ok()?;
            f(dom, dom.get_node(id)?)
        })
    }

    fn edit(
        self,
        f: impl FnOnce(&mut BaseDocument, NodeId, &mut DocumentState) -> Outcome<()>,
    ) -> Status {
        status(|| {
            let (result, removed) = APP.with_borrow_mut(|app| {
                let window = app.document(self.document)?;
                let mut dom = window
                    .dom
                    .try_borrow_mut()
                    .map_err(|_| Status::InvalidState)?;
                let id = self.resolve(&dom, &window.state)?;
                let result = f(&mut dom, id, &mut window.state);
                Ok((result, std::mem::take(&mut window.state.removed)))
            })?;
            drop(removed);
            result
        })
    }
}

#[unsafe(export_name = "KaonNode_IsValid")]
extern "C" fn valid(node: Node) -> c_int {
    (node_type(node) != NodeType::Invalid) as c_int
}

#[unsafe(export_name = "KaonNode_GetType")]
extern "C" fn node_type(node: Node) -> NodeType {
    node.read(|_, n| {
        Some(if n.is_element() {
            NodeType::Element
        } else {
            NodeType::Text
        })
    })
    .unwrap_or_default()
}

#[unsafe(export_name = "KaonNode_AsElement")]
extern "C" fn as_element(node: Node) -> Element {
    if node_type(node) == NodeType::Element {
        node
    } else {
        Element::default()
    }
}

#[unsafe(export_name = "KaonNode_GetParent")]
extern "C" fn parent(node: Node) -> Node {
    node.read(|dom, n| {
        let parent = dom.get_node(n.parent?)?;
        parent.is_element().then(|| node.document.node(parent.id))
    })
    .unwrap_or_default()
}

#[unsafe(export_name = "KaonNode_Remove")]
extern "C" fn detach(node: Node) -> Status {
    node.edit(|dom, id, state| {
        if dom.root_element().id == id {
            return Err(Status::InvalidArgument);
        }
        let parent = dom.get_node(id).unwrap().parent;
        dom.mutate().remove_node(id);
        state.controls.children_changed(dom, parent);
        Ok(())
    })
}

#[unsafe(export_name = "KaonNode_Destroy")]
extern "C" fn destroy_node(node: Node) -> Status {
    node.edit(|dom, id, state| {
        if dom.root_element().id == id {
            return Err(Status::InvalidArgument);
        }
        let parent = dom.get_node(id).unwrap().parent;
        state.destroy(dom, id);
        state.controls.children_changed(dom, parent);
        Ok(())
    })
}

#[unsafe(export_name = "KaonNode_AppendChild")]
extern "C" fn append(parent: Node, child: Node) -> Status {
    parent.edit(|dom, id, state| {
        if parent.document != child.document {
            return Err(Status::InvalidArgument);
        }
        let child = child.resolve(dom, state)?;
        if !dom.get_node(id).unwrap().is_element() {
            return Err(Status::InvalidNodeType);
        }
        if dom.root_element().id == child || dom.node_chain(id).contains(&child) {
            return Err(Status::InvalidArgument);
        }
        let previous = dom.get_node(child).unwrap().parent;
        dom.mutate().append_children(id, &[child]);
        if previous != Some(id) {
            state.controls.children_changed(dom, previous);
        }
        state.controls.children_changed(dom, Some(id));
        forms::inserted(dom, child);
        Ok(())
    })
}
mod class_list;
mod element;
mod events;
mod forms;
mod page;
mod post;
mod selectors;
mod text;

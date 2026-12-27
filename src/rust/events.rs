use super::*;
use blitz_traits::events::DomEventKind;
use std::cell::Cell;
use std::collections::HashSet;
use std::ffi::CString;
use std::ptr;
use std::rc::Weak;

type Callback = extern "C" fn(&Event, *mut c_void);
type Destroy = extern "C" fn(*mut c_void);

// Keep the user data alive independently of the registration. An active
// callback can remove itself while another dispatch still holds a snapshot.
pub(super) struct Cleanup {
    destroy: Destroy,
    user: *mut c_void,
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        (self.destroy)(self.user);
    }
}

struct Listener {
    id: Handle,
    name: Rc<CString>,
    kind: Option<DomEventKind>,
    capture: bool,
    callback: Callback,
    user: *mut c_void,
    cleanup: Option<Rc<Cleanup>>,
}

#[derive(Default)]
pub(super) struct DocumentState {
    pub(super) controls: forms::Controls,
    nodes: HashMap<NodeId, Vec<Rc<Listener>>>,
    // Only handles returned over the ABI can escape a replacement. This keeps
    // repeated text updates from accumulating anonymous old text nodes.
    exposed: RefCell<HashSet<NodeId>>,
    // Node::edit releases these after dropping the registry and DOM borrows.
    pub(super) removed: Vec<Rc<Cleanup>>,
    // Blitz runs default actions after listeners, indexing the original target.
    // Detach deleted targets now but keep their storage until the driver returns.
    active: Option<NodeId>,
    retired: HashSet<NodeId>,
    roots: Vec<NodeId>,
}

impl DocumentState {
    pub fn expose(&self, document: Handle, id: NodeId) -> Node {
        self.exposed.borrow_mut().insert(id);
        document.node(id)
    }

    pub fn detach_children(&mut self, dom: &mut BaseDocument, parent: NodeId) {
        let children = dom.mutate().child_ids(parent);
        for child in children {
            let exposed = blitz_dom::traversal::TreeTraverser::new_with_root(dom, child)
                .any(|id| self.exposed.get_mut().contains(&id));
            if exposed {
                dom.mutate().remove_node(child);
            } else {
                self.destroy(dom, child);
            }
        }
    }

    fn forget(&mut self, id: NodeId) {
        self.exposed.get_mut().remove(&id);
        self.controls.forget(id);
        if let Some(entries) = self.nodes.remove(&id) {
            self.removed
                .extend(entries.into_iter().filter_map(|l| l.cleanup.clone()));
        }
    }

    pub fn live(&self, id: NodeId) -> bool {
        !self.retired.contains(&id)
    }

    pub fn destroy(&mut self, dom: &mut BaseDocument, id: NodeId) {
        if self
            .active
            .is_some_and(|target| dom.node_chain(target).contains(&id))
        {
            for child in blitz_dom::traversal::TreeTraverser::new_with_root(dom, id) {
                self.retired.insert(child);
                self.forget(child);
            }
            dom.mutate().remove_node(id);
            self.roots.push(id);
        } else {
            dom.mutate().remove_and_drop_node_with(id, &mut |n| {
                self.forget(n);
            });
        }
    }

    pub fn finish(&mut self, dom: &mut BaseDocument) {
        for id in self.roots.drain(..) {
            dom.mutate().remove_and_drop_node(id);
        }
        self.retired.clear();
    }
}

unsafe fn register(
    node: Node,
    name: *const c_char,
    callback: Option<Callback>,
    user: *mut c_void,
    capture: bool,
    destroy: Option<Destroy>,
) -> Handle {
    let (Ok(name), Some(callback)) = (unsafe { utf8(name) }, callback) else {
        return Handle::default();
    };
    if name.is_empty() {
        return Handle::default();
    }
    let mut result = Handle::default();
    node.edit(|_, id, listeners| {
        let entries = listeners.nodes.entry(id).or_default();
        // Blitz's parser accepts "onclick" too, but API names match exactly.
        let kind = if name.starts_with("on") {
            None
        } else {
            name.parse().ok()
        };
        let name = entries
            .iter()
            .find(|l| l.name.as_bytes() == name.as_bytes())
            .map(|l| l.name.clone())
            .unwrap_or_else(|| Rc::new(CString::new(name).unwrap()));
        let key = Handle::new();
        entries.push(Rc::new(Listener {
            id: key,
            name,
            kind,
            capture,
            callback,
            user,
            cleanup: destroy.map(|destroy| Rc::new(Cleanup { destroy, user })),
        }));
        result = key;
        Ok(())
    });
    result
}

#[unsafe(export_name = "KaonNode_AddEventListener")]
pub(super) unsafe extern "C" fn add(
    node: Node,
    name: *const c_char,
    callback: Option<Callback>,
    user: *mut c_void,
) -> Handle {
    unsafe { register(node, name, callback, user, false, None) }
}

#[unsafe(export_name = "KaonNode_AddCaptureEventListener")]
unsafe extern "C" fn capture(
    node: Node,
    name: *const c_char,
    callback: Option<Callback>,
    user: *mut c_void,
) -> Handle {
    unsafe { register(node, name, callback, user, true, None) }
}

#[unsafe(export_name = "KaonNode_AddEventListenerEx")]
unsafe extern "C" fn add_ex(
    node: Node,
    name: *const c_char,
    callback: Option<Callback>,
    user: *mut c_void,
    destroy: Option<Destroy>,
) -> Handle {
    unsafe { register(node, name, callback, user, false, destroy) }
}

#[unsafe(export_name = "KaonNode_AddCaptureEventListenerEx")]
unsafe extern "C" fn capture_ex(
    node: Node,
    name: *const c_char,
    callback: Option<Callback>,
    user: *mut c_void,
    destroy: Option<Destroy>,
) -> Handle {
    unsafe { register(node, name, callback, user, true, destroy) }
}

#[unsafe(export_name = "KaonNode_RemoveEventListener")]
pub(super) extern "C" fn remove(node: Node, key: Handle) -> Status {
    node.edit(|_, id, listeners| {
        let list = listeners.nodes.get_mut(&id).ok_or(Status::InvalidHandle)?;
        let index = list
            .iter()
            .position(|l| l.id == key)
            .ok_or(Status::InvalidHandle)?;
        if let Some(cleanup) = &list.remove(index).cleanup {
            listeners.removed.push(cleanup.clone());
        }
        if list.is_empty() {
            listeners.nodes.remove(&id);
        }
        Ok(())
    })
}

#[repr(C)]
#[derive(Default, Copy, Clone)]
struct Init {
    bubbles: c_int,
    cancelable: c_int,
    data: *mut c_void,
}

#[repr(C)]
#[derive(Copy, Clone, PartialEq)]
enum EventPhase {
    Capture = 1,
    Target,
    Bubble,
}

pub(super) struct Event {
    name: Rc<CString>,
    target: Node,
    current: Node,
    phase: EventPhase,
    init: Init,
    prevented: Cell<bool>,
    stopped: Cell<bool>,
    immediate: Cell<bool>,
    details: Details,
}

struct Step {
    node: NodeId,
    phase: EventPhase,
    listeners: Vec<Weak<Listener>>,
}

// Only the registry owns listeners. A snapshot preserves the original path and
// order without extending the lifetime of registrations or their user pointers.
fn plan(
    listeners: &DocumentState,
    chain: &[NodeId],
    name: &str,
    native: Option<&DomEventData>,
    bubbles: bool,
) -> Option<(Rc<CString>, Vec<Step>)> {
    let (&target, ancestors) = chain.split_first()?;
    let mut steps = Vec::new();
    let mut event_name = None;
    let mut visit = |node, phase, capture| {
        let Some(entries) = listeners.nodes.get(&node) else {
            return;
        };
        let mut matches_for_node = Vec::new();
        for entry in entries {
            if entry.capture != capture {
                continue;
            }
            let matches = match (native, entry.kind) {
                (Some(data), Some(kind)) => data.kind() == kind,
                _ => entry.name.as_bytes() == name.as_bytes(),
            };
            if matches {
                event_name.get_or_insert_with(|| entry.name.clone());
                matches_for_node.push(Rc::downgrade(entry));
            }
        }
        if !matches_for_node.is_empty() {
            steps.push(Step {
                node,
                phase,
                listeners: matches_for_node,
            });
        }
    };
    for &id in ancestors.iter().rev() {
        visit(id, EventPhase::Capture, true);
    }
    visit(target, EventPhase::Target, true);
    visit(target, EventPhase::Target, false);
    if bubbles {
        for &id in ancestors {
            visit(id, EventPhase::Bubble, false);
        }
    }
    Some((event_name?, steps))
}

fn dispatch(
    document: Handle,
    chain: &[NodeId],
    name: &str,
    init: Init,
    native: Option<&DomEventData>,
) -> bool {
    let Some((name, steps)) = APP.with_borrow_mut(|app| {
        if app.phase == Phase::Quitting {
            return None;
        }
        let listeners = &app.document(document).ok()?.state;
        let steps = plan(listeners, chain, name, native, init.bubbles != 0)?;
        listeners.expose(document, chain[0]);
        Some(steps)
    }) else {
        return false;
    };
    let target = document.node(chain[0]);
    let mut event = Event {
        name,
        target,
        current: target,
        phase: EventPhase::Target,
        init,
        stopped: Cell::new(false),
        immediate: Cell::new(false),
        prevented: Cell::new(false),
        details: native.map(Details::from).unwrap_or_default(),
    };
    for step in steps {
        event.current = document.node(step.node);
        event.phase = step.phase;
        for entry in step.listeners {
            // Release the strong reference before calling C. Even nested dispatch
            // must see a removal made by a callback that is still on the stack.
            let Some((callback, user, _keep_alive)) = entry
                .upgrade()
                .map(|l| (l.callback, l.user, l.cleanup.clone()))
            else {
                continue;
            };
            if APP.with_borrow(|app| app.phase == Phase::Quitting) {
                return event.prevented.get();
            }
            callback(&event, user);
            if event.immediate.get() {
                break;
            }
        }
        if event.stopped.get() {
            break;
        }
    }
    event.prevented.get()
}

#[unsafe(export_name = "KaonNode_DispatchEvent")]
unsafe extern "C" fn dispatch_custom(node: Node, name: *const c_char, init: *const Init) -> Status {
    status(|| {
        let name = unsafe { utf8(name)? };
        if name.is_empty() {
            return Err(Status::InvalidArgument);
        }
        let init = unsafe { init.as_ref() }.copied().unwrap_or_default();
        let chain = node
            .read(|dom, n| Some(dom.node_chain(n.id)))
            .ok_or(Status::InvalidHandle)?;
        if dispatch(node.document, &chain, name, init, None) {
            Err(Status::DefaultPrevented)
        } else {
            Ok(())
        }
    })
}

pub(super) fn form_event(document: Handle, chain: &[NodeId], name: &str) -> bool {
    dispatch(
        document,
        chain,
        name,
        Init {
            bubbles: 1,
            cancelable: 1,
            ..Init::default()
        },
        None,
    )
}

pub(super) struct Native(pub Handle);

impl EventHandler for Native {
    fn handle_event(
        &mut self,
        chain: &[NodeId],
        event: &mut DomEvent,
        doc: &mut dyn Document,
        state: &mut EventState,
    ) {
        let control_event = matches!(
            event.data,
            DomEventData::Input(_)
                | DomEventData::BeforeInput(_)
                | DomEventData::Click(_)
                | DomEventData::KeyDown(_)
                | DomEventData::Blur(_)
                | DomEventData::Ime(_)
                | DomEventData::Reset(_)
                | DomEventData::Submit(_)
        );
        let Some(document) = APP.with_borrow_mut(|app| {
            let window = app.windows.get_mut(&self.0)?;
            if window.dom.borrow().id() != doc.inner().id() || !window.state.live(event.target) {
                state.prevent_default();
                return None;
            }
            if control_event && !window.state.controls.before_event(&doc.inner(), event) {
                state.prevent_default();
                return None;
            }
            if window.state.nodes.is_empty() && !control_event {
                return None;
            }
            window.state.active = Some(event.target);
            Some(window.document)
        }) else {
            return;
        };
        // Blitz supplies just the target for non-bubbling events. Capture still
        // visits ancestors, so recover their path before invoking any handlers.
        let path;
        let chain = if event.bubbles {
            chain
        } else {
            path = doc.inner().node_chain(event.target);
            &path
        };
        let init = Init {
            bubbles: event.bubbles.into(),
            cancelable: event.cancelable.into(),
            ..Init::default()
        };
        let prevented = dispatch(document, chain, event.name(), init, Some(&event.data));
        let cancel = APP.with_borrow_mut(|app| {
            let Some(window) = app.windows.get_mut(&self.0) else {
                return true;
            };
            if window.document != document {
                return true;
            }
            let document = &mut window.state;
            document.active = None;
            let canceled = prevented || !document.live(event.target) || state.is_cancelled();
            if control_event {
                document
                    .controls
                    .after_event(&mut doc.inner_mut(), event, canceled)
            } else {
                canceled
            }
        });
        let link = !cancel
            && matches!(event.data, DomEventData::Click(_))
            && navigation::activate(self.0, document, chain);
        if cancel || link {
            // The driver only suppresses cancelable defaults. A composition
            // edit is noncancelable to script, but the editor must still
            // honor readonly/disabled. Listeners have already seen its flags.
            if matches!(event.data, DomEventData::BeforeInput(_)) {
                event.cancelable = true;
            }
            state.prevent_default();
        }
    }
}

#[derive(Default)]
struct Details {
    x: f32,
    y: f32,
    button: Option<c_int>,
    key: Option<CString>,
    code: Option<CString>,
    repeat: bool,
    data: Option<CString>,
    value: Option<CString>,
}

impl From<&DomEventData> for Details {
    fn from(data: &DomEventData) -> Self {
        use DomEventData::*;
        let mut out = Self::default();
        match data {
            Click(e)
            | AuxClick(e)
            | DoubleClick(e)
            | ContextMenu(e)
            | PointerDown(e)
            | PointerUp(e)
            | PointerMove(e)
            | PointerOver(e)
            | PointerOut(e)
            | PointerEnter(e)
            | PointerLeave(e)
            | PointerCancel(e)
            | GotPointerCapture(e)
            | LostPointerCapture(e)
            | TouchStart(e)
            | TouchMove(e)
            | TouchEnd(e)
            | TouchCancel(e)
            | MouseDown(e)
            | MouseUp(e)
            | MouseMove(e)
            | MouseOver(e)
            | MouseOut(e)
            | MouseEnter(e)
            | MouseLeave(e) => {
                out.x = e.client_x();
                out.y = e.client_y();
                out.button = Some(e.button as c_int);
            }
            Wheel(e) => {
                out.x = e.client_x();
                out.y = e.client_y();
            }
            DragEnter(e) | DragLeave(e) | DragOver(e) | Drop(e) => {
                out.x = e.client_x();
                out.y = e.client_y();
                out.button = Some(e.button as c_int);
            }
            KeyDown(e) | KeyUp(e) | KeyPress(e) => {
                out.key = CString::new(e.key.to_string()).ok();
                out.code = CString::new(e.code.to_string()).ok();
                out.repeat = e.is_auto_repeating;
            }
            Input(e) | Change(e) => out.value = CString::new(e.value.as_str()).ok(),
            BeforeInput(e) => out.data = e.data.as_deref().and_then(|s| CString::new(s).ok()),
            CompositionStart(e) | CompositionUpdate(e) | CompositionEnd(e) => {
                out.data = CString::new(e.data.as_str()).ok()
            }
            _ => {}
        }
        out
    }
}

// Event references are only valid for the duration of the callback.
#[unsafe(export_name = "KaonEvent_PreventDefault")]
pub(super) extern "C" fn prevent_default(e: &Event) {
    if e.init.cancelable != 0 {
        e.prevented.set(true);
    }
}
#[unsafe(export_name = "KaonEvent_StopPropagation")]
extern "C" fn stop(e: &Event) {
    e.stopped.set(true);
}
#[unsafe(export_name = "KaonEvent_StopImmediatePropagation")]
extern "C" fn stop_immediate(e: &Event) {
    stop(e);
    e.immediate.set(true);
}

#[unsafe(export_name = "KaonEvent_GetType")]
pub(super) extern "C" fn get_type(e: &Event) -> *const c_char {
    e.name.as_ptr()
}
#[unsafe(export_name = "KaonEvent_GetTarget")]
extern "C" fn target(e: &Event) -> Node {
    e.target
}
#[unsafe(export_name = "KaonEvent_GetCurrentTarget")]
pub(super) extern "C" fn current_target(e: &Event) -> Node {
    e.current
}
#[unsafe(export_name = "KaonEvent_GetPhase")]
extern "C" fn phase(e: &Event) -> EventPhase {
    e.phase
}
#[unsafe(export_name = "KaonEvent_GetData")]
extern "C" fn data(e: &Event) -> *mut c_void {
    e.init.data
}
#[unsafe(export_name = "KaonEvent_Bubbles")]
extern "C" fn bubbles(e: &Event) -> c_int {
    (e.init.bubbles != 0).into()
}
#[unsafe(export_name = "KaonEvent_IsCancelable")]
extern "C" fn cancelable(e: &Event) -> c_int {
    (e.init.cancelable != 0).into()
}
#[unsafe(export_name = "KaonEvent_DefaultPrevented")]
extern "C" fn default_prevented(e: &Event) -> c_int {
    e.prevented.get().into()
}
#[unsafe(export_name = "KaonMouseEvent_GetClientX")]
pub(super) extern "C" fn client_x(e: &Event) -> f32 {
    e.details.x
}
#[unsafe(export_name = "KaonMouseEvent_GetClientY")]
extern "C" fn client_y(e: &Event) -> f32 {
    e.details.y
}
#[unsafe(export_name = "KaonMouseEvent_GetButton")]
extern "C" fn button(e: &Event) -> c_int {
    e.details.button.unwrap_or(-1)
}
#[unsafe(export_name = "KaonKeyboardEvent_GetKey")]
extern "C" fn key(e: &Event) -> *const c_char {
    e.details.key.as_ref().map_or(ptr::null(), |s| s.as_ptr())
}
#[unsafe(export_name = "KaonKeyboardEvent_GetCode")]
extern "C" fn code(e: &Event) -> *const c_char {
    e.details.code.as_ref().map_or(ptr::null(), |s| s.as_ptr())
}
#[unsafe(export_name = "KaonKeyboardEvent_IsRepeat")]
extern "C" fn repeat(e: &Event) -> c_int {
    e.details.repeat.into()
}
#[unsafe(export_name = "KaonInputEvent_GetData")]
extern "C" fn input_data(e: &Event) -> *const c_char {
    e.details.data.as_ref().map_or(ptr::null(), |s| s.as_ptr())
}
#[unsafe(export_name = "KaonInputEvent_GetValue")]
extern "C" fn input_value(e: &Event) -> *const c_char {
    e.details.value.as_ref().map_or(ptr::null(), |s| s.as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_traits::events::{BlitzInputEvent, BlitzKeyEvent, KeyState};

    #[test]
    fn native_keyboard_and_input_details() {
        let event = DomEventData::KeyDown(BlitzKeyEvent {
            key: "a".parse().unwrap(),
            code: "KeyA".parse().unwrap(),
            modifiers: Default::default(),
            location: Default::default(),
            is_auto_repeating: true,
            is_composing: false,
            state: KeyState::Pressed,
            text: Some("a".into()),
        });
        let details = Details::from(&event);
        assert_eq!(details.key.as_deref(), Some(c"a"));
        assert_eq!(details.code.as_deref(), Some(c"KeyA"));
        assert!(details.repeat);
        let input = DomEventData::Input(BlitzInputEvent {
            value: "abc".into(),
        });
        let details = Details::from(&input);
        assert_eq!(details.value.as_deref(), Some(c"abc"));
        assert!(details.data.is_none());
    }
}

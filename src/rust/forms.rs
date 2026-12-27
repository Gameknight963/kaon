use super::*;
use blitz_dom::node::{SpecialElementData, TextInputData};
use blitz_dom::traversal::{AncestorTraverser, TreeTraverser};
use blitz_dom::{LocalName, Node as DomNode, QualName, local_name, ns};
use std::borrow::Cow;
use std::collections::HashSet;
use stylo_dom::ElementState;

mod actions;
mod options;
mod properties;
mod selection;
#[cfg(test)]
mod tests;

#[repr(C)]
#[derive(Default, Copy, Clone, Eq, PartialEq)]
enum Kind {
    #[default]
    Invalid,
    Generic,
    Input,
    TextArea,
    Button,
    Select,
    Option,
    Form,
}

impl Kind {
    fn of(node: &DomNode) -> Self {
        let Some(element) = node.element_data() else {
            return Self::Invalid;
        };
        if element.name.ns != ns!(html) {
            return Self::Generic;
        }
        match element.name.local.as_ref() {
            "input" => Self::Input,
            "textarea" => Self::TextArea,
            "button" => Self::Button,
            "select" => Self::Select,
            "option" => Self::Option,
            "form" => Self::Form,
            _ => Self::Generic,
        }
    }
}

#[unsafe(export_name = "KaonElement_GetKind")]
extern "C" fn kind(element: Element) -> Kind {
    element.read(|_, n| Some(Kind::of(n))).unwrap_or_default()
}

fn require(matches: bool) -> Outcome<()> {
    matches.then_some(()).ok_or(Status::InvalidNodeType)
}

fn attr(name: &str) -> QualName {
    QualName::new(None, ns!(), LocalName::from(name))
}

fn is_input(node: &DomNode, ty: &str) -> bool {
    Kind::of(node) == Kind::Input
        && node
            .attr(local_name!("type"))
            .is_some_and(|t| t.eq_ignore_ascii_case(ty))
}

fn is_checkable(node: &DomNode) -> bool {
    is_input(node, "checkbox") || is_input(node, "radio")
}

fn is_text(node: &DomNode) -> bool {
    match Kind::of(node) {
        Kind::TextArea => true,
        Kind::Input => {
            let ty = node.attr(local_name!("type")).unwrap_or("");
            [
                "", "text", "password", "email", "number", "search", "tel", "url",
            ]
            .iter()
            .any(|t| ty.eq_ignore_ascii_case(t))
        }
        _ => false,
    }
}

fn is_control(node: &DomNode) -> bool {
    matches!(
        Kind::of(node),
        Kind::Input | Kind::TextArea | Kind::Button | Kind::Select
    )
}

fn owner(dom: &BaseDocument, id: NodeId) -> Option<NodeId> {
    let node = dom.get_node(id)?;
    if let Some(form) = node.attr(local_name!("form")) {
        return dom
            .get_element_by_id(form)
            .filter(|&id| node.flags.is_in_document() && Kind::of(node.with(id)) == Kind::Form);
    }
    AncestorTraverser::new(dom, id).find(|&id| Kind::of(node.with(id)) == Kind::Form)
}

#[unsafe(export_name = "KaonFormControl_GetForm")]
extern "C" fn form(element: Element) -> Element {
    element
        .read(|dom, n| {
            let id = if Kind::of(n) == Kind::Option {
                options::select(dom, n.id)?
            } else {
                is_control(n).then_some(n.id)?
            };
            Some(element.document.node(owner(dom, id)?))
        })
        .unwrap_or_default()
}

// Blitz owns the live control state. Track which controls no longer follow
// their markup, plus guards against recursive form actions.
#[derive(Default)]
pub(super) struct Controls {
    dirty: HashSet<NodeId>,
    resetting: HashSet<NodeId>,
    submitting: HashSet<NodeId>,
}

impl Controls {
    pub(super) fn forget(&mut self, id: NodeId) {
        self.dirty.remove(&id);
        self.resetting.remove(&id);
        self.submitting.remove(&id);
    }

    pub(super) fn initialize(&mut self, dom: &mut BaseDocument) {
        static SELECT: std::sync::LazyLock<blitz_dom::UserAgentStylesheet> =
            std::sync::LazyLock::new(|| {
                blitz_dom::UserAgentStylesheet::parse(include_str!("forms/select.css"))
            });
        dom.add_user_agent_stylesheet(SELECT.clone());
        self.restore_defaults(dom, None);
    }

    // Restore in tree order. The final checked radio in each named group
    // wins. Avoid a full tree walk per checked input at startup and reset.
    fn restore_defaults(&mut self, dom: &mut BaseDocument, form: Option<NodeId>) {
        let root = form.map_or_else(
            || dom.root_node().id,
            |id| AncestorTraverser::new(dom, id).last().unwrap_or(id),
        );
        let ids: Vec<NodeId> = TreeTraverser::new_with_root(dom, root)
            .filter(|&id| {
                is_control(dom.get_node(id).unwrap())
                    && form.is_none_or(|form| owner(dom, id) == Some(form))
            })
            .collect();
        let mut radios = HashMap::new();
        for id in ids {
            if form.is_none() {
                update_focusability(dom, id);
            }
            self.dirty.remove(&id);
            let node = dom.get_node(id).unwrap();
            if is_checkable(node) {
                let value = node.data.has_attr(local_name!("checked"));
                if value
                    && is_input(node, "radio")
                    && let Some(name) = node.attr(local_name!("name")).filter(|s| !s.is_empty())
                    && let Some(previous) = radios.insert((owner(dom, id), name.to_owned()), id)
                {
                    write_checked(dom, previous, false);
                }
                write_checked(dom, id, value);
            } else if Kind::of(node) == Kind::Select {
                self.reset_select(dom, id);
            } else if is_text(node) && node.element_data().unwrap().text_input_data().is_some() {
                let value = default_text(node).into_owned();
                write_editor(dom, id, &value);
            }
        }
        dom.shell_provider.request_redraw();
    }

    pub(super) fn children_changed(&mut self, dom: &mut BaseDocument, parent: Option<NodeId>) {
        let Some(id) = parent else { return };
        let node = dom.get_node(id).unwrap();
        match Kind::of(node) {
            Kind::TextArea
                if !self.dirty.contains(&id)
                    && node.element_data().unwrap().text_input_data().is_some() =>
            {
                let value = node.text_content();
                write_editor(dom, id, &value);
            }
            Kind::Select => options::normalize(dom, id),
            _ if node
                .element_data()
                .is_some_and(|e| &*e.name.local == "optgroup") =>
            {
                if let Some(select) = options::select(dom, id) {
                    options::normalize(dom, select);
                }
            }
            _ => {}
        }
    }

    pub(super) fn change_attribute(
        &mut self,
        dom: &mut BaseDocument,
        id: NodeId,
        name: QualName,
        value: Option<&str>,
    ) {
        let node = dom.get_node(id).unwrap();
        let kind = Kind::of(node);
        let local = name.local.clone();
        let dirty = self.dirty.contains(&id);
        let was_text = is_text(node);
        let was_checkable = is_checkable(node);
        let was_checked = was_checkable && checked(node);
        // Blitz mirrors value attribute mutations to an existing editor.
        // Protect user edits and textarea content from that side effect.
        let editor = if &*local == "value" && (dirty || kind == Kind::TextArea) && was_text {
            Some(
                dom.get_node_mut(id)
                    .unwrap()
                    .element_data_mut()
                    .unwrap()
                    .special_data
                    .take(),
            )
        } else {
            None
        };
        match value {
            Some(value) => dom.mutate().set_attribute(id, name, value),
            None => dom.mutate().clear_attribute(id, name),
        }
        if let Some(editor) = editor {
            dom.get_node_mut(id)
                .unwrap()
                .element_data_mut()
                .unwrap()
                .special_data = editor;
        }
        let node = dom.get_node(id).unwrap();
        match (kind, local.as_ref()) {
            (Kind::Input, "type") => {
                let checkable = is_checkable(node);
                let text = is_text(node);
                let default = node.data.has_attr(local_name!("checked"));
                if checkable != was_checkable || text != was_text {
                    self.dirty.remove(&id);
                    let el = dom.get_node_mut(id).unwrap().element_data_mut().unwrap();
                    el.set_checkbox_input_checked(false);
                    el.special_data = SpecialElementData::None;
                }
                if checkable {
                    set_checked(dom, id, if was_checkable { was_checked } else { default });
                }
            }
            (Kind::Input, "checked") if was_checkable => {
                set_checked(dom, id, if dirty { was_checked } else { value.is_some() });
            }
            (Kind::Input, "name" | "form") if was_checked => set_checked(dom, id, true),
            (Kind::Option, "selected") if !dirty => {
                options::select_option(dom, id, value.is_some());
            }
            (Kind::Select, "multiple" | "size") => options::normalize(dom, id),
            _ => {}
        }
        if matches!(&*local, "disabled" | "tabindex" | "type")
            && is_control(dom.get_node(id).unwrap())
        {
            update_focusability(dom, id);
        }
    }
}

// Blitz parses disabled as a Rust bool when caching tab stops. HTML uses
// presence, so even disabled="" and disabled="false" must skip the control.
fn update_focusability(dom: &mut BaseDocument, id: NodeId) {
    let node = dom.get_node_mut(id).unwrap();
    if is_input(node, "hidden") || node.data.has_attr(local_name!("disabled")) {
        node.element_data_mut().unwrap().is_focussable = false;
        if node.is_focussed() {
            dom.clear_focus();
        }
    } else {
        node.element_data_mut().unwrap().flush_is_focussable();
    }
}

pub(super) fn inserted(dom: &mut BaseDocument, root: NodeId) {
    // Moving an unchecked radio must not reapply its checked attribute.
    let radios: Vec<NodeId> = TreeTraverser::new_with_root(dom, root)
        .filter(|&id| {
            let n = dom.get_node(id).unwrap();
            is_input(n, "radio") && checked(n)
        })
        .collect();
    for id in radios {
        set_checked(dom, id, true);
    }
}

fn default_text(node: &DomNode) -> Cow<'_, str> {
    match Kind::of(node) {
        Kind::TextArea => text::content(node),
        _ => Cow::Borrowed(node.attr(local_name!("value")).unwrap_or_default()),
    }
}

// Blitz ordinarily creates this editor during layout. A detached node or a
// window before Run must support the same operations as a rendered control.
fn ensure_editor(dom: &mut BaseDocument, id: NodeId) {
    let node = dom.get_node(id).unwrap();
    if node.element_data().unwrap().text_input_data().is_none() {
        let mut data = TextInputData::new(Kind::of(node) == Kind::TextArea);
        data.editor.set_text(&default_text(node));
        dom.get_node_mut(id)
            .unwrap()
            .element_data_mut()
            .unwrap()
            .special_data = SpecialElementData::TextInput(data);
    }
}

fn write_editor(dom: &mut BaseDocument, id: NodeId, value: &str) {
    ensure_editor(dom, id);
    let node = dom.get_node(id).unwrap();
    if node
        .element_data()
        .unwrap()
        .text_input_data()
        .unwrap()
        .editor
        .raw_text()
        == value
    {
        return;
    }
    // The Blitz mutator also updates its private focus/commit snapshot and
    // selection. Restore the markup directly without writing the editor again.
    let original = node.attr(local_name!("value")).map(str::to_owned);
    let name = attr("value");
    dom.mutate().set_attribute(id, name.clone(), value);
    let attrs = &mut dom
        .get_node_mut(id)
        .unwrap()
        .element_data_mut()
        .unwrap()
        .attrs;
    if let Some(original) = original {
        attrs.set(name, &original);
    } else {
        attrs.remove(&name);
    }
}

fn live_text(node: &DomNode) -> Cow<'_, str> {
    if let Some(data) = node.element_data().unwrap().text_input_data() {
        Cow::Borrowed(data.editor.raw_text())
    } else if is_checkable(node) {
        Cow::Borrowed(node.attr(local_name!("value")).unwrap_or("on"))
    } else {
        default_text(node)
    }
}

fn checked(node: &DomNode) -> bool {
    node.element_data()
        .unwrap()
        .checkbox_input_checked()
        .unwrap_or_else(|| node.data.has_attr(local_name!("checked")))
}

fn write_checked(dom: &mut BaseDocument, id: NodeId, value: bool) {
    if dom
        .get_node(id)
        .unwrap()
        .element_data()
        .unwrap()
        .checkbox_input_checked()
        == Some(value)
    {
        return;
    }
    dom.snapshot_node_state_only(id);
    let node = dom.get_node_mut(id).unwrap();
    let element = node.element_data_mut().unwrap();
    element.special_data = SpecialElementData::CheckboxInput(value);
    element.set_checkbox_input_checked(value);
    node.mark_ancestors_dirty();
    dom.shell_provider.request_redraw();
}

fn set_checked(dom: &mut BaseDocument, id: NodeId, value: bool) {
    let node = dom.get_node(id).unwrap();
    if value
        && is_input(node, "radio")
        && let Some(name) = node.attr(local_name!("name")).filter(|s| !s.is_empty())
    {
        let form = owner(dom, id);
        let root = AncestorTraverser::new(dom, id).last().unwrap_or(id);
        let others: Vec<NodeId> = TreeTraverser::new_with_root(dom, root)
            .filter(|&other| {
                let peer = node.with(other);
                other != id
                    && is_input(peer, "radio")
                    && peer.attr(local_name!("name")) == Some(name)
                    && checked(peer)
                    && owner(dom, other) == form
            })
            .collect();
        for peer in others {
            write_checked(dom, peer, false);
        }
    }
    write_checked(dom, id, value);
}

#[unsafe(export_name = "KaonInputElement_GetChecked")]
unsafe extern "C" fn get_checked(element: Element, output: *mut c_int) -> Status {
    element.edit(|dom, id, _| {
        let n = dom.get_node(id).unwrap();
        require(is_checkable(n))?;
        *unsafe { output.as_mut() }.ok_or(Status::InvalidArgument)? = checked(n).into();
        Ok(())
    })
}

#[unsafe(export_name = "KaonInputElement_SetChecked")]
extern "C" fn put_checked(element: Element, checked: c_int) -> Status {
    element.edit(|dom, id, state| {
        require(is_checkable(dom.get_node(id).unwrap()))?;
        state.controls.dirty.insert(id);
        set_checked(dom, id, checked != 0);
        Ok(())
    })
}

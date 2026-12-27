use super::*;

pub(super) fn select(dom: &BaseDocument, id: NodeId) -> Option<NodeId> {
    AncestorTraverser::new(dom, id).find(|&id| Kind::of(dom.get_node(id).unwrap()) == Kind::Select)
}

fn options(node: &DomNode) -> impl DoubleEndedIterator<Item = NodeId> + '_ {
    node.children
        .iter()
        .flat_map(move |id| {
            let child = node.with(*id);
            if child
                .element_data()
                .is_some_and(|e| e.name.local == local_name!("optgroup"))
            {
                child.children.as_slice()
            } else {
                std::slice::from_ref(id)
            }
        })
        .copied()
        .filter(move |&id| Kind::of(node.with(id)) == Kind::Option)
}

pub(super) fn disabled(node: &DomNode) -> bool {
    node.data.has_attr(local_name!("disabled"))
        || node.parent.is_some_and(|id| {
            let parent = node.with(id);
            parent
                .element_data()
                .is_some_and(|el| el.name.local == local_name!("optgroup"))
                && parent.data.has_attr(local_name!("disabled"))
        })
}

pub(super) fn value(node: &DomNode) -> Cow<'_, str> {
    if let Some(value) = node.attr(local_name!("value")) {
        return Cow::Borrowed(value);
    }
    Cow::Owned(
        text::content(node)
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    )
}

fn is_selected(node: &DomNode) -> bool {
    node.element_data()
        .unwrap()
        .element_state
        .contains(ElementState::CHECKED)
}

pub(super) fn select_value(node: &DomNode) -> Cow<'_, str> {
    options(node)
        .map(|id| node.with(id))
        .find(|n| is_selected(n))
        .map(value)
        .unwrap_or_default()
}

pub(super) fn set_selected_state(dom: &mut BaseDocument, id: NodeId, selected: bool) {
    if is_selected(dom.get_node(id).unwrap()) != selected {
        dom.snapshot_node_and(id, ElementState::CHECKED, |node| {
            node.element_data_mut()
                .unwrap()
                .element_state
                .set(ElementState::CHECKED, selected);
            node.mark_ancestors_dirty();
        });
    }
}

pub(super) fn select_option(dom: &mut BaseDocument, id: NodeId, selected: bool) {
    set_selected_state(dom, id, selected);
    if let Some(parent) = select(dom, id) {
        let select = dom.get_node(parent).unwrap();
        if selected && !select.data.has_attr(local_name!("multiple")) {
            replace_selection(dom, parent, Some(id));
        } else {
            normalize(dom, parent);
        }
    }
    dom.shell_provider.request_redraw();
}

fn replace_selection(dom: &mut BaseDocument, id: NodeId, choice: Option<NodeId>) {
    let node = dom.get_node(id).unwrap();
    let changed: Vec<NodeId> = options(node)
        .filter(|&id| is_selected(node.with(id)) != (Some(id) == choice))
        .collect();
    for option in changed {
        set_selected_state(dom, option, Some(option) == choice);
    }
}

pub(super) fn normalize(dom: &mut BaseDocument, id: NodeId) {
    let node = dom.get_node(id).unwrap();
    if node.data.has_attr(local_name!("multiple")) {
        return;
    }
    let size = node
        .attr(local_name!("size"))
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1);
    let mut choice = options(node).rfind(|&id| is_selected(node.with(id)));
    if choice.is_none() && size <= 1 {
        choice = options(node).find(|&id| !disabled(node.with(id)));
    }
    replace_selection(dom, id, choice);
}

impl Controls {
    pub(super) fn set_select_value(&mut self, dom: &mut BaseDocument, id: NodeId, new_value: &str) {
        let node = dom.get_node(id).unwrap();
        let choice = options(node).find(|&id| value(node.with(id)) == new_value);
        self.choose(dom, id, choice);
    }

    // Value and SelectedIndex always replace the selection, even for multiple.
    pub(super) fn choose(&mut self, dom: &mut BaseDocument, id: NodeId, choice: Option<NodeId>) {
        replace_selection(dom, id, choice);
        if let Some(choice) = choice {
            self.dirty.insert(choice);
        }
        dom.shell_provider.request_redraw();
    }

    pub(super) fn reset_select(&mut self, dom: &mut BaseDocument, id: NodeId) {
        let options: Vec<NodeId> = options(dom.get_node(id).unwrap()).collect();
        for option in options {
            self.dirty.remove(&option);
            let default = dom
                .get_node(option)
                .unwrap()
                .data
                .has_attr(local_name!("selected"));
            set_selected_state(dom, option, default);
        }
        normalize(dom, id);
    }
}

fn expanded(node: &DomNode) -> bool {
    node.element_data()
        .unwrap()
        .element_state
        .contains(ElementState::OPEN)
}

fn list_box(node: &DomNode) -> bool {
    node.data.has_attr(local_name!("multiple"))
        || node
            .attr(local_name!("size"))
            .and_then(|s| s.parse::<usize>().ok())
            .is_some_and(|n| n > 1)
}

pub(super) fn set_open(dom: &mut BaseDocument, id: NodeId, open: bool) {
    if expanded(dom.get_node(id).unwrap()) != open {
        dom.snapshot_node_and(id, ElementState::OPEN, |node| {
            node.element_data_mut()
                .unwrap()
                .element_state
                .set(ElementState::OPEN, open);
            node.mark_ancestors_dirty();
        });
        dom.shell_provider.request_redraw();
    }
}

impl Controls {
    pub(super) fn click_select(&mut self, dom: &mut BaseDocument, id: NodeId, event: &DomEvent) {
        dom.set_focus_to(id);
        let select = dom.get_node(id).unwrap();
        let list = list_box(select);
        if !list && !expanded(select) {
            set_open(dom, id, true);
            return;
        }
        let option = std::iter::once(event.target)
            .chain(AncestorTraverser::new(dom, event.target))
            .take_while(|&other| other != id)
            .find(|&item| Kind::of(select.with(item)) == Kind::Option);
        if let Some(option) = option {
            let item = select.with(option);
            if disabled(item) {
                return;
            }
            let multiple = select.data.has_attr(local_name!("multiple"));
            let selected = is_selected(item);
            if multiple || !selected {
                self.dirty.insert(option);
                select_option(dom, option, !selected);
                actions::notify_edit(dom, id, event);
            }
        }
        if !list {
            set_open(dom, id, false);
        }
    }

    pub(super) fn select_key(
        &mut self,
        dom: &mut BaseDocument,
        event: &DomEvent,
        key: &keyboard_types::Key,
    ) -> bool {
        use keyboard_types::{Key, NamedKey};
        let id = event.target;
        let select = dom.get_node(id).unwrap();
        if !list_box(select) {
            if matches!(key, Key::Named(NamedKey::Enter))
                || matches!(key, Key::Character(c) if c == " ")
            {
                set_open(dom, id, !expanded(select));
                return true;
            }
            if matches!(key, Key::Named(NamedKey::Escape)) && expanded(select) {
                set_open(dom, id, false);
                return true;
            }
        }
        let Key::Named(
            direction @ (NamedKey::ArrowUp | NamedKey::ArrowDown | NamedKey::Home | NamedKey::End),
        ) = key
        else {
            return false;
        };
        let enabled: Vec<NodeId> = options(select)
            .filter(|&id| !disabled(select.with(id)))
            .collect();
        let current = enabled.iter().position(|&id| is_selected(select.with(id)));
        let option = match direction {
            NamedKey::ArrowDown => enabled.get(current.map_or(0, |i| i + 1)),
            NamedKey::ArrowUp => current
                .unwrap_or(enabled.len())
                .checked_sub(1)
                .and_then(|i| enabled.get(i)),
            NamedKey::Home => enabled.first(),
            _ => enabled.last(),
        };
        if let Some(&choice) = option
            && !is_selected(select.with(choice))
        {
            self.choose(dom, id, Some(choice));
            actions::notify_edit(dom, id, event);
        }
        true
    }
}

#[unsafe(export_name = "KaonSelectElement_GetLength")]
unsafe extern "C" fn length(element: Element, output: *mut c_int) -> Status {
    element.edit(|dom, id, _| {
        require(Kind::of(dom.get_node(id).unwrap()) == Kind::Select)?;
        *unsafe { output.as_mut() }.ok_or(Status::InvalidArgument)? =
            options(dom.get_node(id).unwrap())
                .count()
                .try_into()
                .map_err(|_| Status::Error)?;
        Ok(())
    })
}

#[unsafe(export_name = "KaonSelectElement_GetOption")]
extern "C" fn option(element: Element, index: c_int) -> Element {
    element
        .read(|_, n| {
            (Kind::of(n) == Kind::Select).then_some(())?;
            let id = options(n).nth(index.try_into().ok()?)?;
            Some(element.document.node(id))
        })
        .unwrap_or_default()
}

#[unsafe(export_name = "KaonSelectElement_GetSelectedIndex")]
unsafe extern "C" fn index(element: Element, output: *mut c_int) -> Status {
    element.edit(|dom, id, _| {
        let node = dom.get_node(id).unwrap();
        require(Kind::of(node) == Kind::Select)?;
        let index = options(node).position(|id| is_selected(node.with(id)));
        *unsafe { output.as_mut() }.ok_or(Status::InvalidArgument)? =
            index.map_or(-1, |i| i as c_int);
        Ok(())
    })
}

#[unsafe(export_name = "KaonSelectElement_SetSelectedIndex")]
extern "C" fn set_index(element: Element, index: c_int) -> Status {
    element.edit(|dom, id, state| {
        require(Kind::of(dom.get_node(id).unwrap()) == Kind::Select)?;
        let choice = usize::try_from(index)
            .ok()
            .and_then(|i| options(dom.get_node(id).unwrap()).nth(i));
        state.controls.choose(dom, id, choice);
        Ok(())
    })
}

#[unsafe(export_name = "KaonOptionElement_GetSelected")]
unsafe extern "C" fn selected(element: Element, output: *mut c_int) -> Status {
    element.edit(|dom, id, _| {
        let node = dom.get_node(id).unwrap();
        require(Kind::of(node) == Kind::Option)?;
        *unsafe { output.as_mut() }.ok_or(Status::InvalidArgument)? = is_selected(node).into();
        Ok(())
    })
}

#[unsafe(export_name = "KaonOptionElement_SetSelected")]
extern "C" fn set_selected(element: Element, selected: c_int) -> Status {
    element.edit(|dom, id, state| {
        require(Kind::of(dom.get_node(id).unwrap()) == Kind::Option)?;
        state.controls.dirty.insert(id);
        select_option(dom, id, selected != 0);
        Ok(())
    })
}

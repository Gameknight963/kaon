use super::*;
use std::borrow::Cow;

impl Node {
    pub(super) fn lookup(
        self,
        find: impl FnOnce(&BaseDocument, &blitz_dom::Node) -> Option<NodeId>,
    ) -> Node {
        self.document
            .with_dom(|dom, state| {
                let id = self.resolve(dom, state).ok()?;
                Some(state.expose(self.document, find(dom, dom.get_node(id)?)?))
            })
            .unwrap_or_default()
    }
}

fn visible(dom: &BaseDocument, id: NodeId, elements: bool) -> bool {
    dom.get_node(id)
        .is_some_and(|n| n.is_element() || (!elements && n.is_text_node()))
}

fn count(node: Node, elements: bool) -> usize {
    node.read(|dom, n| {
        Some(
            n.children
                .iter()
                .filter(|&&id| visible(dom, id, elements))
                .count(),
        )
    })
    .unwrap_or_default()
}

fn child(node: Node, index: usize, elements: bool, reverse: bool) -> Node {
    node.lookup(|dom, n| {
        let mut ids = n
            .children
            .iter()
            .copied()
            .filter(|&id| visible(dom, id, elements));
        if reverse {
            ids.next_back()
        } else {
            ids.nth(index)
        }
    })
}

fn sibling(node: Node, elements: bool, previous: bool) -> Node {
    node.lookup(|dom, n| {
        let parent = dom.get_node(n.parent?)?;
        let index = parent.children.iter().position(|&id| id == n.id)?;
        if previous {
            parent.children[..index]
                .iter()
                .rev()
                .copied()
                .find(|&id| visible(dom, id, elements))
        } else {
            parent.children[index + 1..]
                .iter()
                .copied()
                .find(|&id| visible(dom, id, elements))
        }
    })
}

#[unsafe(export_name = "KaonNode_GetChildNodeCount")]
extern "C" fn child_count(node: Node) -> usize {
    count(node, false)
}
#[unsafe(export_name = "KaonNode_GetChildNode")]
extern "C" fn child_at(node: Node, index: usize) -> Node {
    child(node, index, false, false)
}
#[unsafe(export_name = "KaonElement_GetChildElementCount")]
extern "C" fn element_count(node: Node) -> usize {
    count(node, true)
}
#[unsafe(export_name = "KaonElement_GetChild")]
extern "C" fn element_at(node: Node, index: usize) -> Node {
    child(node, index, true, false)
}

macro_rules! relative {
    ($name:ident, $export:literal, $node:ident, $body:expr) => {
        #[unsafe(export_name=$export)]
        extern "C" fn $name($node: Node) -> Node {
            $body
        }
    };
}
relative!(
    first,
    "KaonNode_GetFirstChild",
    n,
    child(n, 0, false, false)
);
relative!(last, "KaonNode_GetLastChild", n, child(n, 0, false, true));
relative!(
    first_element,
    "KaonElement_GetFirstElementChild",
    n,
    child(n, 0, true, false)
);
relative!(
    last_element,
    "KaonElement_GetLastElementChild",
    n,
    child(n, 0, true, true)
);
relative!(next, "KaonNode_GetNextSibling", n, sibling(n, false, false));
relative!(
    previous,
    "KaonNode_GetPreviousSibling",
    n,
    sibling(n, false, true)
);
relative!(
    next_element,
    "KaonNode_GetNextElementSibling",
    n,
    sibling(n, true, false)
);
relative!(
    previous_element,
    "KaonNode_GetPreviousElementSibling",
    n,
    sibling(n, true, true)
);

#[unsafe(export_name = "KaonNode_IsConnected")]
extern "C" fn connected(node: Node) -> c_int {
    node.read(|dom, n| Some(dom.node_chain(n.id).contains(&dom.root_element().id) as c_int))
        .unwrap_or_default()
}

#[unsafe(export_name = "KaonNode_Contains")]
extern "C" fn contains(node: Node, other: Node) -> c_int {
    if node.document != other.document {
        return 0;
    }
    node.document
        .with_dom(|dom, state| {
            let id = node.resolve(dom, state).ok()?;
            let target = other.resolve(dom, state).ok()?;
            Some(dom.node_chain(target).contains(&id) as c_int)
        })
        .unwrap_or_default()
}

fn validate(
    parent: Node,
    id: NodeId,
    child: Node,
    dom: &BaseDocument,
    state: &DocumentState,
) -> Outcome<NodeId> {
    if parent.document != child.document {
        return Err(Status::InvalidArgument);
    }
    if !dom.get_node(id).unwrap().is_element() {
        return Err(Status::InvalidNodeType);
    }
    let child = child.resolve(dom, state)?;
    if dom.root_element().id == child || dom.node_chain(id).contains(&child) {
        return Err(Status::InvalidArgument);
    }
    Ok(child)
}

fn direct(
    parent: Node,
    id: NodeId,
    reference: Node,
    dom: &BaseDocument,
    state: &DocumentState,
) -> Outcome<NodeId> {
    if parent.document != reference.document {
        return Err(Status::InvalidArgument);
    }
    let reference = reference.resolve(dom, state)?;
    if dom.get_node(reference).unwrap().parent != Some(id) {
        return Err(Status::InvalidArgument);
    }
    Ok(reference)
}

pub(super) fn insert(parent: Node, child: Node, before: Option<Node>, replace: bool) -> Status {
    parent.edit(|dom, id, state| {
        let child = validate(parent, id, child, dom, state)?;
        let previous = dom.get_node(child).unwrap().parent;
        if let Some(reference) = before {
            let anchor = direct(parent, id, reference, dom, state)?;
            if anchor == child {
                return Ok(());
            }
            let mut m = dom.mutate();
            m.insert_nodes_before(anchor, &[child]);
            if replace {
                m.remove_node(anchor);
            }
        } else {
            dom.mutate().append_children(id, &[child]);
        }
        if previous != Some(id) {
            state.controls.children_changed(dom, previous);
        }
        state.controls.children_changed(dom, Some(id));
        forms::inserted(dom, child);
        Ok(())
    })
}

#[unsafe(export_name = "KaonNode_InsertBefore")]
extern "C" fn insert_before(parent: Node, child: Node, reference: Node) -> Status {
    insert(
        parent,
        child,
        (reference.document.id != 0 || reference.id != 0).then_some(reference),
        false,
    )
}

#[unsafe(export_name = "KaonNode_ReplaceChild")]
extern "C" fn replace_child(parent: Node, child: Node, old: Node) -> Status {
    insert(parent, child, Some(old), true)
}

#[unsafe(export_name = "KaonNode_RemoveChild")]
extern "C" fn remove_child(parent: Node, child: Node) -> Status {
    parent.edit(|dom, id, state| {
        let child = direct(parent, id, child, dom, state)?;
        dom.mutate().remove_node(child);
        state.controls.children_changed(dom, Some(id));
        Ok(())
    })
}

#[unsafe(export_name = "KaonNode_ReplaceChildren")]
unsafe extern "C" fn replace_children(parent: Node, children: *const Node, count: usize) -> Status {
    parent.edit(|dom, id, state| {
        if !dom.get_node(id).unwrap().is_element() {
            return Err(Status::InvalidNodeType);
        }
        if count > isize::MAX as usize / size_of::<Node>() || (count > 0 && children.is_null()) {
            return Err(Status::InvalidArgument);
        }
        let nodes = if count == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(children, count) }
        };
        let mut seen = std::collections::HashSet::new();
        let mut ids = Vec::new();
        // Validate the entire operation before touching the old tree. A repeated
        // node moves to its final position, just like successive appends.
        for &node in nodes.iter().rev() {
            let key = validate(parent, id, node, dom, state)?;
            if seen.insert(key) {
                ids.push(key);
            }
        }
        ids.reverse();
        let mut parents = std::collections::HashSet::new();
        for &key in &ids {
            if let Some(old) = dom.get_node(key).unwrap().parent {
                dom.mutate().remove_node(key);
                parents.insert(old);
            }
        }
        state.detach_children(dom, id);
        if !ids.is_empty() {
            dom.mutate().append_children(id, &ids);
        }
        parents.insert(id);
        for old in parents {
            if dom.get_node(old).is_some() {
                state.controls.children_changed(dom, Some(old));
            }
        }
        for child in ids {
            forms::inserted(dom, child);
        }
        Ok(())
    })
}

fn copy_node(dom: &mut BaseDocument, id: NodeId) -> Option<NodeId> {
    let n = dom.get_node(id)?;
    if n.is_text_node() {
        let data = n.text_content();
        return Some(dom.mutate().create_text_node(&data));
    }
    let e = n.element_data()?;
    let name = e.name.clone();
    let attrs = e.attrs().to_vec();
    Some(dom.mutate().create_element(name, attrs))
}

#[unsafe(export_name = "KaonNode_CloneNode")]
extern "C" fn clone_node(node: Node, deep: c_int) -> Node {
    node.document
        .with_dom(|dom, state| {
            let source = node.resolve(dom, state).ok()?;
            let root = copy_node(dom, source)?;
            if deep != 0 {
                let mut stack = vec![(source, root)];
                while let Some((from, to)) = stack.pop() {
                    let mut copies = Vec::new();
                    let children = dom.mutate().child_ids(from);
                    for child in children {
                        if let Some(copy) = copy_node(dom, child) {
                            copies.push(copy);
                            stack.push((child, copy));
                        }
                    }
                    if !copies.is_empty() {
                        dom.mutate().append_children(to, &copies);
                    }
                }
            }
            styles::initialize(dom, root);
            Some(state.expose(node.document, root))
        })
        .unwrap_or_default()
}

fn html(n: &blitz_dom::Node, outer: bool) -> Option<Cow<'_, str>> {
    n.element_data()?;
    if outer {
        return Some(Cow::Owned(n.outer_html()));
    }
    let mut markup = String::new();
    for &id in &n.children {
        n.with(id).write_outer_html(&mut markup);
    }
    Some(Cow::Owned(markup))
}

macro_rules! markup {
    ($get:ident, $alloc:ident, $name:literal, $outer:literal) => {
        #[unsafe(export_name=concat!("KaonElement_Get",$name))]
        unsafe extern "C" fn $get(node: Node, buffer: *mut c_char, capacity: usize) -> usize {
            unsafe { text::copy_string(node, buffer, capacity, |n| html(n, $outer)) }
        }
        #[unsafe(export_name=concat!("KaonElement_Get",$name,"Alloc"))]
        extern "C" fn $alloc(node: Node) -> *mut c_char {
            text::alloc_string(node, |n| html(n, $outer))
        }
    };
}
markup!(inner, inner_alloc, "InnerHtml", false);
markup!(outer, outer_alloc, "OuterHtml", true);

#[unsafe(export_name = "KaonElement_SetInnerHtml")]
unsafe extern "C" fn set_html(node: Node, html: *const c_char) -> Status {
    node.edit(|dom, id, state| {
        let html = unsafe { utf8(html)? };
        if !dom.get_node(id).unwrap().is_element() {
            return Err(Status::InvalidNodeType);
        }
        state.detach_children(dom, id);
        dom.mutate().set_inner_html(id, html);
        styles::initialize(dom, id);
        state.controls.children_changed(dom, Some(id));
        forms::inserted(dom, id);
        Ok(())
    })
}

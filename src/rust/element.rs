use super::*;
use blitz_dom::{LocalName, QualName, ns};
use std::borrow::Cow;

impl Handle {
    fn element(self, lookup: impl FnOnce(&mut BaseDocument) -> Option<NodeId>) -> Element {
        self.with_dom(lookup)
            .map(|id| Element {
                node: self.node(id),
            })
            .unwrap_or_default()
    }
}

#[unsafe(export_name = "KaonDocument_GetDocumentElement")]
extern "C" fn root(doc: Handle) -> Element {
    doc.element(|dom| Some(dom.try_root_element()?.id))
}

#[unsafe(export_name = "KaonDocument_GetBody")]
extern "C" fn body(doc: Handle) -> Element {
    doc.element(|dom| dom.query_selector("html > body").ok().flatten())
}

#[unsafe(export_name = "KaonDocument_GetElementById")]
pub(super) unsafe extern "C" fn find(doc: Handle, name: *const c_char) -> Element {
    doc.element(|dom| dom.get_element_by_id(unsafe { utf8(name).ok()? }))
}

#[unsafe(export_name = "KaonDocument_QuerySelector")]
unsafe extern "C" fn query(doc: Handle, selector: *const c_char) -> Element {
    doc.element(|dom| {
        dom.query_selector(unsafe { utf8(selector).ok()? })
            .ok()
            .flatten()
    })
}

#[unsafe(export_name = "KaonElement_QuerySelector")]
unsafe extern "C" fn query_in(element: Element, selector: *const c_char) -> Element {
    element.node.document.element(|dom| {
        let id = element.node.resolve(dom).ok()?;
        dom.get_node(id)?.element_data()?;
        dom.query_selector_in(id, unsafe { utf8(selector).ok()? })
            .ok()
            .flatten()
    })
}

#[unsafe(export_name = "KaonDocument_CreateTextNode")]
unsafe extern "C" fn create_text(doc: Handle, value: *const c_char) -> Node {
    doc.with_dom(|dom| {
        let value = unsafe { utf8(value).ok()? };
        Some(doc.node(dom.mutate().create_text_node(value)))
    })
    .unwrap_or_default()
}

#[unsafe(export_name = "KaonDocument_CreateElement")]
unsafe extern "C" fn create_element(doc: Handle, tag: *const c_char) -> Element {
    doc.element(|dom| {
        let tag = unsafe { utf8(tag).ok()? };
        let mut chars = tag.chars();
        if !chars.next()?.is_alphabetic()
            || !chars.all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
        {
            return None;
        }
        let name = QualName::new(None, ns!(html), LocalName::from(tag.to_ascii_lowercase()));
        Some(dom.mutate().create_element(name, Vec::new()))
    })
}

fn tag_name(node: &blitz_dom::Node) -> Option<Cow<'_, str>> {
    Some(Cow::Borrowed(&node.element_data()?.name.local))
}

#[unsafe(export_name = "KaonElement_GetTagName")]
unsafe extern "C" fn get_tag(element: Element, buffer: *mut c_char, capacity: usize) -> usize {
    unsafe { text::copy_string(element.node, buffer, capacity, tag_name) }
}

#[unsafe(export_name = "KaonElement_GetTagNameAlloc")]
extern "C" fn alloc_tag(element: Element) -> *mut c_char {
    text::alloc_string(element.node, tag_name)
}

fn attribute_name(node: &blitz_dom::Node, name: &str) -> Option<LocalName> {
    if name.is_empty()
        || name
            .chars()
            .any(|c| c.is_ascii_whitespace() || matches!(c, '/' | '>' | '<' | '=' | '"' | '\''))
    {
        return None;
    }
    let html = node.element_data()?.name.ns == ns!(html);
    Some(if html && name.bytes().any(|b| b.is_ascii_uppercase()) {
        LocalName::from(name.to_ascii_lowercase())
    } else {
        LocalName::from(name)
    })
}

fn attribute<'a>(node: &'a blitz_dom::Node, name: &str) -> Option<Cow<'a, str>> {
    let local = attribute_name(node, name)?;
    node.element_data()?.attr(local).map(Cow::Borrowed)
}

#[unsafe(export_name = "KaonElement_HasAttribute")]
unsafe extern "C" fn has_attr(element: Element, name: *const c_char) -> c_int {
    element
        .node
        .read(|_, n| attribute(n, unsafe { utf8(name).ok()? }).map(|_| ()))
        .is_some() as c_int
}

#[unsafe(export_name = "KaonElement_GetAttribute")]
unsafe extern "C" fn get_attr(
    element: Element,
    name: *const c_char,
    buffer: *mut c_char,
    capacity: usize,
) -> usize {
    unsafe {
        text::copy_string(element.node, buffer, capacity, |n| {
            attribute(n, utf8(name).ok()?)
        })
    }
}

#[unsafe(export_name = "KaonElement_GetAttributeAlloc")]
unsafe extern "C" fn alloc_attr(element: Element, name: *const c_char) -> *mut c_char {
    text::alloc_string(element.node, |n| attribute(n, unsafe { utf8(name).ok()? }))
}

impl Element {
    fn edit_attribute(self, name: Outcome<&str>, value: Option<Outcome<&str>>) -> Status {
        self.node.edit(|dom, id, _| {
            let node = dom.get_node(id).ok_or(Status::InvalidHandle)?;
            if !node.is_element() {
                return Err(Status::InvalidNodeType);
            }
            let local = attribute_name(node, name?).ok_or(Status::InvalidArgument)?;
            let name = QualName::new(None, ns!(), local);
            match value {
                Some(value) => dom.mutate().set_attribute(id, name, value?),
                None => dom.mutate().clear_attribute(id, name),
            }
            Ok(())
        })
    }
}

#[unsafe(export_name = "KaonElement_SetAttribute")]
unsafe extern "C" fn set_attr(
    element: Element,
    name: *const c_char,
    value: *const c_char,
) -> Status {
    unsafe { element.edit_attribute(utf8(name), Some(utf8(value))) }
}

#[unsafe(export_name = "KaonElement_RemoveAttribute")]
unsafe extern "C" fn remove_attr(element: Element, name: *const c_char) -> Status {
    element.edit_attribute(unsafe { utf8(name) }, None)
}

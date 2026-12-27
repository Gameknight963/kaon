use super::*;
use std::borrow::Cow;
use std::ptr;

#[unsafe(export_name = "KaonNode_SetText")]
pub(super) unsafe extern "C" fn set_text(node: Node, text: *const c_char) -> Status {
    replace_text(node, unsafe { utf8(text) })
}

#[unsafe(export_name = "KaonNode_SetTextN")]
unsafe extern "C" fn set_text_n(node: Node, text: *const c_char, length: usize) -> Status {
    if length == 0 {
        return replace_text(node, Ok(""));
    }
    if text.is_null() || length > isize::MAX as usize {
        return Status::InvalidArgument;
    }
    // The caller guarantees exactly this many readable bytes, not a trailing NUL.
    let bytes = unsafe { std::slice::from_raw_parts(text.cast::<u8>(), length) };
    if bytes.contains(&0) {
        return Status::InvalidArgument;
    }
    replace_text(
        node,
        std::str::from_utf8(bytes).map_err(|_| Status::InvalidArgument),
    )
}

fn replace_text(node: Node, text: Outcome<&str>) -> Status {
    node.edit(|dom, id, state| {
        let text = text?;
        if dom.get_node(id).unwrap().is_text_node() {
            dom.mutate().set_node_text(id, text);
            state
                .controls
                .children_changed(dom, dom.get_node(id).unwrap().parent);
            return Ok(());
        }
        replace_children(dom, id, state, text);
        Ok(())
    })
}

pub(super) fn replace_children(
    dom: &mut BaseDocument,
    id: NodeId,
    state: &mut DocumentState,
    text: &str,
) {
    let children = dom.mutate().child_ids(id);
    for child in children {
        state.destroy(dom, child);
    }
    if !text.is_empty() {
        let mut edit = dom.mutate();
        let child = edit.create_text_node(text);
        edit.append_children(id, &[child]);
    }
    state.controls.children_changed(dom, Some(id));
}

// Borrow the common single-string cases and let Blitz join mixed content.
pub(super) fn content(n: &blitz_dom::Node) -> Cow<'_, str> {
    if let Some(text) = n.text_data() {
        return Cow::Borrowed(&text.content);
    }
    match &n.children[..] {
        [] => Cow::Borrowed(""),
        [child] if let Some(text) = n.with(*child).text_data() => Cow::Borrowed(&text.content),
        _ => Cow::Owned(n.text_content()),
    }
}

#[unsafe(export_name = "KaonNode_GetText")]
unsafe extern "C" fn get_text(node: Node, buffer: *mut c_char, capacity: usize) -> usize {
    unsafe { copy_string(node, buffer, capacity, |n| Some(content(n))) }
}

#[unsafe(export_name = "KaonNode_GetTextAlloc")]
extern "C" fn get_text_alloc(node: Node) -> *mut c_char {
    alloc_string(node, |n| Some(content(n)))
}

unsafe fn write_text(buffer: *mut c_char, text: &str) {
    unsafe {
        ptr::copy_nonoverlapping(text.as_ptr(), buffer.cast(), text.len());
        buffer.add(text.len()).write(0);
    }
}

pub(super) unsafe fn copy_string(
    node: Node,
    buffer: *mut c_char,
    capacity: usize,
    get: impl FnOnce(&blitz_dom::Node) -> Option<Cow<'_, str>>,
) -> usize {
    if capacity != 0 {
        if buffer.is_null() {
            return usize::MAX;
        }
        unsafe { buffer.write(0) };
    }
    node.read(|_, n| {
        let text = get(n)?;
        if text.as_bytes().contains(&0) {
            return None;
        }
        if capacity != 0 {
            let end = text.floor_char_boundary(capacity - 1);
            unsafe { write_text(buffer, &text[..end]) };
        }
        Some(text.len())
    })
    .unwrap_or(usize::MAX)
}

// Allocate and release in the same runtime, even if the host uses another CRT.
unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

pub(super) fn alloc_string(
    node: Node,
    get: impl FnOnce(&blitz_dom::Node) -> Option<Cow<'_, str>>,
) -> *mut c_char {
    node.read(|_, n| {
        let text = get(n)?;
        if text.as_bytes().contains(&0) {
            return None;
        }
        let buffer = unsafe { malloc(text.len() + 1) }.cast::<c_char>();
        if !buffer.is_null() {
            unsafe { write_text(buffer, &text) };
        }
        Some(buffer)
    })
    .unwrap_or(ptr::null_mut())
}

#[unsafe(export_name = "Kaon_Free")]
unsafe extern "C" fn kaon_free(buffer: *mut c_void) {
    unsafe { free(buffer) }
}

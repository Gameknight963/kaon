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
    node.edit(|dom, id, clicks| {
        let text = text?;
        let mut edit = dom.mutate();
        for child in edit.child_ids(id) {
            edit.remove_and_drop_node_with(child, &mut |n| {
                clicks.remove(&n);
            });
        }
        if !text.is_empty() {
            let child = edit.create_text_node(text);
            edit.append_children(id, &[child]);
        }
        Ok(())
    })
}

// Keep the DOM borrow local. Empty elements and single text children need
// no intermediate allocation. Blitz joins mixed content in document order.
fn with_text<T>(node: Node, read: impl FnOnce(&str) -> T) -> Option<T> {
    boundary(|| {
        APP.with_borrow_mut(|app| {
            let window = app.document(node.document).ok()?;
            let dom = window.dom.try_borrow().ok()?;
            let element = dom.get_node(node.resolve(&dom).ok()?)?;
            let text = match &element.children[..] {
                [] => Cow::Borrowed(""),
                [child] if element.with(*child).is_text_node() => {
                    Cow::Borrowed(element.with(*child).text_data()?.content.as_str())
                }
                _ => Cow::Owned(element.text_content()),
            };
            if text.as_bytes().contains(&0) {
                return None;
            }
            Some(read(&text))
        })
    })
}

// Caller guarantees space for text.len() bytes plus the terminator.
unsafe fn write_text(buffer: *mut c_char, text: &str) {
    unsafe {
        ptr::copy_nonoverlapping(text.as_ptr(), buffer.cast(), text.len());
        buffer.add(text.len()).write(0);
    }
}

#[unsafe(export_name = "KaonNode_GetText")]
unsafe extern "C" fn get_text(node: Node, buffer: *mut c_char, capacity: usize) -> usize {
    if capacity != 0 {
        if buffer.is_null() {
            return usize::MAX;
        }
        unsafe { buffer.write(0) };
    }
    with_text(node, |text| {
        if capacity != 0 {
            let end = text.floor_char_boundary(capacity - 1);
            unsafe { write_text(buffer, &text[..end]) };
        }
        text.len()
    })
    .unwrap_or(usize::MAX)
}

// Allocate and release in the same runtime, even if the host uses another CRT.
unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
    fn free(ptr: *mut c_void);
}

#[unsafe(export_name = "KaonNode_GetTextAlloc")]
extern "C" fn get_text_alloc(node: Node) -> *mut c_char {
    with_text(node, |text| {
        let buffer = unsafe { malloc(text.len() + 1) }.cast::<c_char>();
        if !buffer.is_null() {
            unsafe { write_text(buffer, text) };
        }
        buffer
    })
    .unwrap_or(ptr::null_mut())
}

#[unsafe(export_name = "Kaon_Free")]
unsafe extern "C" fn kaon_free(buffer: *mut c_void) {
    unsafe { free(buffer) }
}

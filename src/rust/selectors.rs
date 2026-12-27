use super::*;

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
    element
        .read(|dom, n| {
            n.element_data()?;
            let id = dom
                .query_selector_in(n.id, unsafe { utf8(selector).ok()? })
                .ok()??;
            Some(element.document.node(id))
        })
        .unwrap_or_default()
}

#[unsafe(export_name = "KaonElement_Matches")]
unsafe extern "C" fn matches(element: Element, selector: *const c_char) -> c_int {
    element
        .read(|dom, n| {
            dom.matches_selector(n.id, unsafe { utf8(selector).ok()? })
                .ok()
        })
        .unwrap_or(false)
        .into()
}

#[unsafe(export_name = "KaonElement_Closest")]
unsafe extern "C" fn closest(element: Element, selector: *const c_char) -> Element {
    element
        .read(|dom, n| {
            let id = dom.closest(n.id, unsafe { utf8(selector).ok()? }).ok()??;
            Some(element.document.node(id))
        })
        .unwrap_or_default()
}

// Keep the result in Blitz's small vector until the destination is known.
// A caller-supplied buffer never requires a second native allocation.
unsafe fn query_all(
    document: Handle,
    scope: Option<Element>,
    selector: *const c_char,
    destination: impl FnOnce(usize) -> Option<(*mut Element, usize)>,
) -> usize {
    document
        .with_dom(|dom, state| {
            let selector = unsafe { utf8(selector).ok()? };
            let root = match scope {
                Some(element) => {
                    let id = element.resolve(dom, state).ok()?;
                    dom.get_node(id)?.element_data()?;
                    id
                }
                None => dom.root_node().id,
            };
            let matches = dom
                .query_selector_all_in(root, selector)
                .unwrap_or_default();
            let (buffer, capacity) = destination(matches.len())?;
            for (i, &id) in matches.iter().take(capacity).enumerate() {
                unsafe { buffer.add(i).write(document.node(id)) };
            }
            Some(matches.len())
        })
        .unwrap_or(usize::MAX)
}

unsafe fn copy_matches(
    document: Handle,
    scope: Option<Element>,
    selector: *const c_char,
    buffer: *mut Element,
    capacity: usize,
) -> usize {
    if capacity != 0 && buffer.is_null() {
        return usize::MAX;
    }
    unsafe { query_all(document, scope, selector, |_| Some((buffer, capacity))) }
}

unsafe fn alloc_matches(
    document: Handle,
    scope: Option<Element>,
    selector: *const c_char,
    output: *mut *mut Element,
) -> usize {
    if output.is_null() {
        return usize::MAX;
    }
    unsafe { output.write(std::ptr::null_mut()) };
    unsafe {
        query_all(document, scope, selector, |count| {
            let buffer = allocate::<Element>(count);
            if count != 0 && buffer.is_null() {
                return None;
            }
            output.write(buffer);
            Some((buffer, count))
        })
    }
}

#[unsafe(export_name = "KaonDocument_QuerySelectorAll")]
unsafe extern "C" fn document_all(
    doc: Handle,
    selector: *const c_char,
    buffer: *mut Element,
    capacity: usize,
) -> usize {
    unsafe { copy_matches(doc, None, selector, buffer, capacity) }
}

#[unsafe(export_name = "KaonElement_QuerySelectorAll")]
unsafe extern "C" fn element_all(
    element: Element,
    selector: *const c_char,
    buffer: *mut Element,
    capacity: usize,
) -> usize {
    unsafe { copy_matches(element.document, Some(element), selector, buffer, capacity) }
}

#[unsafe(export_name = "KaonDocument_QuerySelectorAllAlloc")]
unsafe extern "C" fn document_all_alloc(
    doc: Handle,
    selector: *const c_char,
    output: *mut *mut Element,
) -> usize {
    unsafe { alloc_matches(doc, None, selector, output) }
}

#[unsafe(export_name = "KaonElement_QuerySelectorAllAlloc")]
unsafe extern "C" fn element_all_alloc(
    element: Element,
    selector: *const c_char,
    output: *mut *mut Element,
) -> usize {
    unsafe { alloc_matches(element.document, Some(element), selector, output) }
}

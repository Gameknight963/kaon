use super::*;
use blitz_dom::{QualName, local_name, ns};
fn read(node: Node, name: &str, computed: bool) -> Option<String> {
    node.document.with_dom(|dom, state| {
        let id = node.resolve(dom, state).ok()?;
        let e = dom.get_node(id)?.element_data()?;
        if computed {
            dom.resolve_at_frame_time();
            return Some(dom.resolved_style_value(id, name));
        }
        let attr = e.attr(local_name!("style")).unwrap_or_default();
        Some(if name.is_empty() {
            dom.style_attr_serialize(attr).to_string()
        } else {
            dom.style_attr_get_property(attr, name)
        })
    })
}

macro_rules! getter {
    ($get:ident,$alloc:ident,$name:literal,$computed:literal) => {
        #[unsafe(export_name=concat!("KaonElement_Get",$name))]
        unsafe extern "C" fn $get(
            node: Node,
            name: *const c_char,
            buffer: *mut c_char,
            capacity: usize,
        ) -> usize {
            boundary(|| unsafe {
                match utf8(name).ok().and_then(|n| read(node, n, $computed)) {
                    Some(value) => text::copy_value(&value, buffer, capacity),
                    None => text::missing(buffer, capacity),
                }
            })
        }
        #[unsafe(export_name=concat!("KaonElement_Get",$name,"Alloc"))]
        unsafe extern "C" fn $alloc(node: Node, name: *const c_char) -> *mut c_char {
            boundary(|| {
                unsafe { utf8(name) }
                    .ok()
                    .and_then(|n| read(node, n, $computed))
                    .map(|s| text::alloc_value(&s))
                    .unwrap_or_default()
            })
        }
    };
}
getter!(get, alloc, "StyleProperty", false);
getter!(computed, alloc_computed, "ComputedStyle", true);

#[unsafe(export_name = "KaonElement_SetStyleProperty")]
unsafe extern "C" fn set(
    node: Node,
    name: *const c_char,
    value: *const c_char,
    important: c_int,
) -> Status {
    node.edit(|dom, id, _| {
        let name = unsafe { utf8(name)? };
        let value = unsafe { utf8(value)? };
        let e = dom
            .get_node(id)
            .unwrap()
            .element_data()
            .ok_or(Status::InvalidNodeType)?;
        let current = e.attr(local_name!("style")).unwrap_or_default();
        let Some(changed) = dom.style_attr_set_property(current, name, value, important != 0)
        else {
            return Ok(());
        };
        let key = QualName::new(None, ns!(), local_name!("style"));
        dom.mutate().set_attribute(id, key, &changed);
        Ok(())
    })
}

#[unsafe(export_name = "KaonElement_RemoveStyleProperty")]
unsafe extern "C" fn remove(node: Node, name: *const c_char) -> Status {
    unsafe { set(node, name, c"".as_ptr(), 0) }
}

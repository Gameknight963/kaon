use super::*;
use blitz_dom::{QualName, local_name, ns, traversal::TreeTraverser};
use cssparser::{Parser, Token};
use std::borrow::Cow;
use style::stylesheets::Origin;

const REGION: &str = "app-region";
const INTERNAL: &str = "--kaon-app-region";

fn property(name: &str) -> &str {
    if name.eq_ignore_ascii_case(REGION) {
        INTERNAL
    } else {
        name
    }
}

// Translate declaration names only. Preserve author strings, comments, URLs,
// custom-property values and selectors, including inside nested rules.
fn declarations(
    parser: &mut Parser<'_>,
    from: &str,
    offsets: &mut Vec<std::ops::Range<usize>>,
    depth: usize,
) {
    if depth > 128 {
        return;
    }
    let mut start = true;
    loop {
        let offset = parser.position().byte_index();
        let Ok(token) = parser.next_including_whitespace_and_comments() else {
            break;
        };
        match token {
            Token::WhiteSpace(_) | Token::Comment(_) => {}
            Token::Semicolon => start = true,
            Token::CurlyBracketBlock => {
                let _: Result<_, cssparser::ParseError<()>> = parser.parse_nested_block(|nested| {
                    declarations(nested, from, offsets, depth + 1);
                    Ok(())
                });
                start = true;
            }
            Token::Ident(ident) if start && ident.eq_ignore_ascii_case(from) => {
                let end = parser.position().byte_index();
                if parser.try_parse(|p| p.expect_colon()).is_ok() {
                    offsets.push(offset..end);
                }
                start = false;
            }
            _ => start = false,
        }
    }
}

fn translate<'a>(source: &'a str, from: &str, to: &str) -> Cow<'a, str> {
    if source.len() < from.len() || !source.contains(':') {
        return Cow::Borrowed(source);
    }
    let mut offsets = Vec::new();
    declarations(&mut Parser::new(source), from, &mut offsets, 0);
    if offsets.is_empty() {
        return Cow::Borrowed(source);
    }
    let mut out = String::with_capacity(source.len());
    let mut start = 0;
    for range in offsets {
        out.push_str(&source[start..range.start]);
        out.push_str(to);
        start = range.end;
    }
    out.push_str(&source[start..]);
    Cow::Owned(out)
}

pub(super) fn css(source: &str) -> Cow<'_, str> {
    translate(source, REGION, INTERNAL)
}

pub(super) fn sheet_region(dom: &mut BaseDocument, id: NodeId) {
    let Some(n) = dom.get_node(id) else { return };
    if n.element_data()
        .is_none_or(|e| e.name.local != local_name!("style"))
        || !dom.node_chain(id).contains(&dom.root_element().id)
    {
        return;
    }
    let source = n.text_content();
    if let Cow::Owned(rewritten) = css(&source) {
        let sheet = dom.make_stylesheet(rewritten, Origin::Author);
        dom.add_stylesheet_for_node(sheet, id);
    }
}

pub(super) fn inline_region(dom: &mut BaseDocument, id: NodeId) {
    let Some(source) = dom.get_node(id).and_then(|n| n.attr(local_name!("style"))) else {
        return;
    };
    if let Cow::Owned(rewritten) = css(source) {
        let region = dom.style_attr_get_property(&rewritten, INTERNAL);
        if !region.is_empty() {
            dom.mutate().set_style_property(id, INTERNAL, &region);
        }
    }
}

pub(super) fn initialize(dom: &mut BaseDocument, root: NodeId) {
    let candidates: Vec<NodeId> = TreeTraverser::new_with_root(dom, root)
        .filter(|&id| {
            dom.get_node(id)
                .and_then(|n| n.element_data())
                .is_some_and(|e| {
                    e.name.local == local_name!("style") || e.has_attr(local_name!("style"))
                })
        })
        .collect();
    for id in candidates {
        sheet_region(dom, id);
        inline_region(dom, id);
    }
}

pub(super) fn drag_region(dom: &BaseDocument, x: f32, y: f32) -> bool {
    dom.element_from_point(x, y).is_some_and(|id| {
        dom.resolved_style_value(id, INTERNAL)
            .trim()
            .eq_ignore_ascii_case("drag")
    })
}

fn read(node: Node, name: &str, computed: bool) -> Option<String> {
    node.document.with_dom(|dom, state| {
        let id = node.resolve(dom, state).ok()?;
        let e = dom.get_node(id)?.element_data()?;
        if computed {
            dom.resolve_at_frame_time();
            return Some(dom.resolved_style_value(id, property(name)));
        }
        let attr = css(e.attr(local_name!("style")).unwrap_or_default());
        Some(if name.is_empty() {
            translate(&dom.style_attr_serialize(&attr), INTERNAL, REGION).into_owned()
        } else {
            dom.style_attr_get_property(&attr, property(name))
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
        let current = css(e.attr(local_name!("style")).unwrap_or_default());
        let Some(changed) =
            dom.style_attr_set_property(&current, property(name), value, important != 0)
        else {
            return Ok(());
        };
        let public = translate(&changed, INTERNAL, REGION);
        let key = QualName::new(None, ns!(), local_name!("style"));
        dom.mutate().set_attribute(id, key, &public);
        inline_region(dom, id);
        Ok(())
    })
}

#[unsafe(export_name = "KaonElement_RemoveStyleProperty")]
unsafe extern "C" fn remove(node: Node, name: *const c_char) -> Status {
    unsafe { set(node, name, c"".as_ptr(), 0) }
}

#[test]
fn rewrite_declarations_only() {
    let source = r#"@media screen { .app-region { content: 'app-region: drag'; APP-REGION :drag; --app-region:1 } }"#;
    assert_eq!(css(source), source.replace("APP-REGION", INTERNAL));
}

#[test]
fn titlebar_uses_cascade_and_respects_exclusions() {
    let app = create();
    let html = c"<!doctype html><style>body {margin:0} header {app-region:drag; height:60px} button {app-region:no-drag; width:60px; height:50px}</style><header id=bar><button id=b>X</button></header>";
    let window = unsafe { create_window(app, c"Titlebar".as_ptr(), html.as_ptr()) };
    let doc = get_document(window);
    let bar = unsafe { element::find(doc, c"bar".as_ptr()) };
    let button = unsafe { element::find(doc, c"b".as_ptr()) };
    assert_eq!(read(bar, REGION, true).unwrap().trim(), "drag");
    assert_eq!(read(button, REGION, true).unwrap().trim(), "no-drag");
    doc.with_dom(|dom, _| {
        assert!(drag_region(dom, 100., 20.));
        assert!(!drag_region(dom, 20., 20.));
        Some(())
    })
    .unwrap();
    assert_eq!(
        unsafe { set(button, c"app-region".as_ptr(), c"drag".as_ptr(), 0) },
        Status::Ok
    );
    assert_eq!(read(button, REGION, true).unwrap().trim(), "drag");
    assert_eq!(destroy_app(app), Status::Ok);
}

use super::*;

fn value(node: &DomNode, kind: Kind, default: bool) -> Option<Cow<'_, str>> {
    if Kind::of(node) != kind {
        return None;
    }
    Some(match kind {
        Kind::Select => options::select_value(node),
        Kind::Option => options::value(node),
        _ if default => default_text(node),
        _ => live_text(node),
    })
}

pub(super) fn set_value(
    element: Element,
    kind: Kind,
    default: bool,
    value: Outcome<&str>,
) -> Status {
    element.edit(|dom, id, state| {
        let value = value?;
        let n = dom.get_node(id).unwrap();
        require(Kind::of(n) == kind)?;
        match kind {
            Kind::Select => state.controls.set_select_value(dom, id, value),
            Kind::TextArea if default => text::replace_children(dom, id, state, value),
            _ if !default && is_text(n) => {
                state.controls.dirty.insert(id);
                write_editor(dom, id, value);
            }
            _ => state
                .controls
                .change_attribute(dom, id, attr("value"), Some(value)),
        }
        Ok(())
    })
}

macro_rules! string_property {
    ($module:ident, $prefix:literal, $name:literal, $kind:ident, $default:literal) => {
        mod $module {
            use super::*;

            #[unsafe(export_name = concat!($prefix, "_Get", $name))]
            unsafe extern "C" fn get(
                element: Element,
                buffer: *mut c_char,
                capacity: usize,
            ) -> usize {
                unsafe {
                    text::copy_string(element, buffer, capacity, |n| {
                        value(n, Kind::$kind, $default)
                    })
                }
            }

            #[unsafe(export_name = concat!($prefix, "_Get", $name, "Alloc"))]
            extern "C" fn alloc(element: Element) -> *mut c_char {
                text::alloc_string(element, |n| value(n, Kind::$kind, $default))
            }

            #[unsafe(export_name = concat!($prefix, "_Set", $name))]
            unsafe extern "C" fn set(element: Element, value: *const c_char) -> Status {
                set_value(element, Kind::$kind, $default, unsafe { utf8(value) })
            }
        }
    };
}

string_property!(input, "KaonInputElement", "Value", Input, false);
string_property!(
    input_default,
    "KaonInputElement",
    "DefaultValue",
    Input,
    true
);
string_property!(textarea, "KaonTextAreaElement", "Value", TextArea, false);
string_property!(
    textarea_default,
    "KaonTextAreaElement",
    "DefaultValue",
    TextArea,
    true
);
string_property!(select, "KaonSelectElement", "Value", Select, false);
string_property!(option, "KaonOptionElement", "Value", Option, false);

macro_rules! boolean_attribute {
    ($module:ident, $prefix:literal, $name:literal, $attr:literal, $valid:expr) => {
        mod $module {
            use super::*;

            #[unsafe(export_name = concat!($prefix, "_Get", $name))]
            unsafe extern "C" fn get(element: Element, output: *mut c_int) -> Status {
                element.edit(|dom, id, _| {
                    let node = dom.get_node(id).unwrap();
                    require(($valid)(node))?;
                    *unsafe { output.as_mut() }.ok_or(Status::InvalidArgument)? =
                        node.data.has_attr(LocalName::from($attr)).into();
                    Ok(())
                })
            }

            #[unsafe(export_name = concat!($prefix, "_Set", $name))]
            extern "C" fn set(element: Element, value: c_int) -> Status {
                element.edit(|dom, id, state| {
                    require(($valid)(dom.get_node(id).unwrap()))?;
                    state.controls.change_attribute(
                        dom,
                        id,
                        attr($attr),
                        (value != 0).then_some("true"),
                    );
                    Ok(())
                })
            }
        }
    };
}

boolean_attribute!(
    disabled,
    "KaonFormControl",
    "Disabled",
    "disabled",
    |n: &DomNode| is_control(n) || Kind::of(n) == Kind::Option
);
boolean_attribute!(
    readonly,
    "KaonTextControl",
    "ReadOnly",
    "readonly",
    |n: &DomNode| matches!(Kind::of(n), Kind::Input | Kind::TextArea)
);
boolean_attribute!(
    default_checked,
    "KaonInputElement",
    "DefaultChecked",
    "checked",
    is_checkable
);
boolean_attribute!(
    multiple,
    "KaonSelectElement",
    "Multiple",
    "multiple",
    |n: &DomNode| Kind::of(n) == Kind::Select
);
boolean_attribute!(
    default_selected,
    "KaonOptionElement",
    "DefaultSelected",
    "selected",
    |n: &DomNode| Kind::of(n) == Kind::Option
);

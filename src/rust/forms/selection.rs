use super::*;

const UTF8: c_int = 0;
const UTF16: c_int = 1;

fn validate(node: &DomNode, unit: c_int) -> Outcome<()> {
    require(is_text(node) && !is_input(node, "email") && !is_input(node, "number"))?;
    if !matches!(unit, UTF8 | UTF16) {
        return Err(Status::InvalidArgument);
    }
    Ok(())
}

#[unsafe(export_name = "KaonTextControl_GetSelection")]
unsafe extern "C" fn get_selection(
    element: Element,
    unit: c_int,
    start: *mut usize,
    end: *mut usize,
) -> Status {
    if start.is_null() || end.is_null() {
        return Status::InvalidArgument;
    }
    element.edit(|dom, id, _| {
        let node = dom.get_node(id).unwrap();
        validate(node, unit)?;
        let (a, b) = match node.element_data().unwrap().text_input_data() {
            None => (0, 0),
            Some(input) => {
                let selection = input.selection_data();
                let range = if unit == UTF8 {
                    selection.utf8_range
                } else {
                    selection.utf16_range
                };
                (range.start, range.end)
            }
        };
        unsafe {
            start.write(a);
            end.write(b);
        }
        Ok(())
    })
}

fn byte_offset(text: &str, unit: c_int, offset: usize) -> Outcome<usize> {
    if unit == UTF8 {
        let offset = offset.min(text.len());
        return text
            .is_char_boundary(offset)
            .then_some(offset)
            .ok_or(Status::InvalidArgument);
    }
    let mut remaining = offset;
    for (index, c) in text.char_indices() {
        if remaining == 0 {
            return Ok(index);
        }
        remaining = remaining
            .checked_sub(c.len_utf16())
            .ok_or(Status::InvalidArgument)?;
    }
    Ok(text.len())
}

#[unsafe(export_name = "KaonTextControl_SetSelectionRange")]
extern "C" fn set_selection(element: Element, unit: c_int, start: usize, end: usize) -> Status {
    element.edit(|dom, id, _| {
        let node = dom.get_node(id).unwrap();
        validate(node, unit)?;
        let (start, end) = {
            let text = live_text(node);
            let end = byte_offset(&text, unit, end)?;
            (byte_offset(&text, unit, start)?.min(end), end)
        };
        ensure_editor(dom, id);
        dom.with_text_input(id, |mut driver| {
            driver.refresh_layout();
            driver.select_byte_range(start, end);
        });
        dom.shell_provider.request_redraw();
        Ok(())
    })
}

#[unsafe(export_name = "KaonTextControl_SelectAll")]
pub(super) extern "C" fn select_all(element: Element) -> Status {
    set_selection(element, UTF8, 0, usize::MAX)
}

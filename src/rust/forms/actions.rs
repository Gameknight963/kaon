use super::*;
use blitz_traits::events::{
    BlitzInputEvent, BlitzResetEvent, BlitzSubmitEvent, EventDispatchSource,
};

#[unsafe(export_name = "KaonDocument_GetActiveElement")]
pub(super) extern "C" fn active(document: Handle) -> Element {
    document.element(|dom| {
        let n = dom.get_node(dom.get_focussed_node_id()?)?;
        n.is_focussed().then_some(n.id)
    })
}

#[unsafe(export_name = "KaonElement_Focus")]
pub(super) extern "C" fn focus(element: Element) -> Status {
    element.edit(|dom, id, _| {
        let n = dom.get_node(id).unwrap();
        require(n.is_element())?;
        if n.flags.is_in_document()
            && !n.data.has_attr(local_name!("disabled"))
            && !is_input(n, "hidden")
            && (n.is_focussable()
                || n.attr(local_name!("tabindex"))
                    .is_some_and(|s| s.parse::<i32>().is_ok()))
        {
            if is_text(n) {
                ensure_editor(dom, id);
            }
            dom.set_focus_to(id);
            dom.shell_provider.request_redraw();
        }
        Ok(())
    })
}

#[unsafe(export_name = "KaonElement_Blur")]
pub(super) extern "C" fn blur(element: Element) -> Status {
    element.edit(|dom, id, _| {
        let n = dom.get_node(id).unwrap();
        require(n.is_element())?;
        if n.is_focussed() {
            dom.clear_focus();
            dom.shell_provider.request_redraw();
        }
        Ok(())
    })
}

pub(super) fn notify_edit(dom: &mut BaseDocument, id: NodeId, event: &DomEvent) {
    let node = dom.get_node(id).unwrap();
    let value = if Kind::of(node) == Kind::Select {
        options::select_value(node).into_owned()
    } else {
        checked(node).to_string()
    };
    for data in [DomEventData::Input, DomEventData::Change] {
        dom.queue_event(DomEvent::new(
            id,
            data(BlitzInputEvent {
                value: value.clone(),
            }),
            EventDispatchSource::UserAgent,
            event.timestamp,
        ));
    }
}

impl Controls {
    pub(crate) fn before_event(&mut self, dom: &BaseDocument, event: &DomEvent) -> bool {
        let id = event.target;
        match &event.data {
            DomEventData::Input(_)
                if dom
                    .get_node(id)
                    .is_some_and(|n| is_text(n) || is_checkable(n)) =>
            {
                self.dirty.insert(id);
            }
            DomEventData::Reset(_) => return self.resetting.insert(id),
            DomEventData::Submit(_) => return self.submitting.insert(id),
            _ => {}
        }
        true
    }

    pub(crate) fn after_event(
        &mut self,
        dom: &mut BaseDocument,
        event: &DomEvent,
        canceled: bool,
    ) -> bool {
        let id = event.target;
        match &event.data {
            DomEventData::Reset(_) => {
                self.resetting.remove(&id);
                if !canceled {
                    self.restore_defaults(dom, Some(id));
                }
                true
            }
            DomEventData::Submit(_) => {
                self.submitting.remove(&id);
                canceled
            }
            DomEventData::BeforeInput(_) | DomEventData::Ime(_) if !canceled => {
                let n = dom.get_node(id).unwrap();
                n.data.has_attr(local_name!("readonly")) || n.data.has_attr(local_name!("disabled"))
            }
            DomEventData::Click(_) if !canceled => self.activate(dom, event),
            DomEventData::Blur(_)
                if !canceled && Kind::of(dom.get_node(id).unwrap()) == Kind::Select =>
            {
                options::set_open(dom, id, false);
                false
            }
            DomEventData::KeyDown(key)
                if !canceled && !key.is_composing && key.state.is_pressed() =>
            {
                self.key_down(dom, event, key)
            }
            _ => canceled,
        }
    }

    fn key_down(
        &mut self,
        dom: &mut BaseDocument,
        event: &DomEvent,
        key: &blitz_traits::events::BlitzKeyEvent,
    ) -> bool {
        use keyboard_types::{Key, NamedKey};
        let id = event.target;
        let n = dom.get_node(id).unwrap();
        if !is_control(n) || n.data.has_attr(local_name!("disabled")) {
            return false;
        }
        if Kind::of(n) == Kind::Select {
            return self.select_key(dom, event, &key.key);
        }
        let enter = key.key == Key::Named(NamedKey::Enter);
        let space = matches!(&key.key, Key::Character(c) if c == " ");
        let button = Kind::of(n) == Kind::Button
            || is_input(n, "button")
            || is_input(n, "submit")
            || is_input(n, "reset");
        if button && (enter || space) || is_checkable(n) && space {
            let click = n.synthetic_click_event(key.modifiers);
            dom.queue_event(DomEvent::new(
                id,
                click,
                EventDispatchSource::UserAgent,
                event.timestamp,
            ));
            return true;
        }
        if enter
            && Kind::of(n) == Kind::Input
            && is_text(n)
            && let Some(form) = owner(dom, id)
        {
            let root = AncestorTraverser::new(dom, form).last().unwrap_or(form);
            let submitter = TreeTraverser::new_with_root(dom, root).find(|&id| {
                n.with(id)
                    .element_data()
                    .is_some_and(|e| e.is_submit_button())
                    && owner(dom, id) == Some(form)
            });
            if let Some(button) = submitter {
                let node = n.with(button);
                if !node.data.has_attr(local_name!("disabled")) {
                    let click = node.synthetic_click_event(key.modifiers);
                    dom.queue_event(DomEvent::new(
                        button,
                        click,
                        EventDispatchSource::UserAgent,
                        event.timestamp,
                    ));
                }
            } else {
                dom.queue_event(DomEvent::new(
                    form,
                    DomEventData::Submit(BlitzSubmitEvent { submitter: None }),
                    EventDispatchSource::UserAgent,
                    event.timestamp,
                ));
            }
            return true;
        }
        false
    }

    fn activate(&mut self, dom: &mut BaseDocument, event: &DomEvent) -> bool {
        let Some(id) = std::iter::once(event.target)
            .chain(AncestorTraverser::new(dom, event.target))
            .find_map(|id| {
                let n = dom.get_node(id)?;
                if is_control(n) {
                    Some(id)
                } else if &*n.element_data()?.name.local == "label" {
                    dom.label_bound_input_element(id).map(|n| n.id)
                } else {
                    None
                }
            })
        else {
            return false;
        };
        let n = dom.get_node(id).unwrap();
        if n.data.has_attr(local_name!("disabled")) {
            return true;
        }
        if Kind::of(n) == Kind::Select {
            self.click_select(dom, id, event);
            return true;
        }
        let el = n.element_data().unwrap();
        if el.is_reset_button() || el.is_submit_button() {
            let data = if el.is_reset_button() {
                DomEventData::Reset(BlitzResetEvent)
            } else {
                DomEventData::Submit(BlitzSubmitEvent {
                    submitter: Some(id),
                })
            };
            if let Some(form) = owner(dom, id) {
                dom.queue_event(DomEvent::new(
                    form,
                    data,
                    EventDispatchSource::UserAgent,
                    event.timestamp,
                ));
            }
            return true;
        }
        // Blitz's radio action groups by name alone. Scope it to radios with
        // the same form owner, just like programmatic Checked assignments.
        if !is_checkable(n) {
            return false;
        }
        let value = !checked(n);
        if value || is_input(n, "checkbox") {
            self.dirty.insert(id);
            set_checked(dom, id, value);
            notify_edit(dom, id, event);
        }
        dom.set_focus_to(id);
        true
    }
}

fn request(form: Element, reset: bool) -> Status {
    // A handler can synchronously mutate the form, cancel, or destroy the
    // window. Never keep the document borrowed across the call to the host.
    let mut chain = None;
    let result = form.edit(|dom, id, state| {
        require(Kind::of(dom.get_node(id).unwrap()) == Kind::Form)?;
        let pending = if reset {
            &mut state.controls.resetting
        } else {
            &mut state.controls.submitting
        };
        if pending.insert(id) {
            chain = Some(dom.node_chain(id));
        }
        Ok(())
    });
    let Some(chain) = chain else { return result };
    let canceled = boundary(|| {
        events::form_event(
            form.document,
            &chain,
            if reset { "reset" } else { "submit" },
        )
    });
    form.edit(|dom, id, state| {
        if reset {
            state.controls.resetting.remove(&id);
        } else {
            state.controls.submitting.remove(&id);
        }
        if canceled {
            return Err(Status::DefaultPrevented);
        }
        if reset {
            state.controls.restore_defaults(dom, Some(id));
        } else {
            dom.submit_form(id, id);
        }
        Ok(())
    })
}

#[unsafe(export_name = "KaonFormElement_Reset")]
extern "C" fn reset(form: Element) -> Status {
    request(form, true)
}

#[unsafe(export_name = "KaonFormElement_RequestSubmit")]
extern "C" fn request_submit(form: Element) -> Status {
    request(form, false)
}

#[unsafe(export_name = "KaonFormElement_Submit")]
extern "C" fn submit(form: Element) -> Status {
    form.edit(|dom, id, _| {
        require(Kind::of(dom.get_node(id).unwrap()) == Kind::Form)?;
        dom.submit_form(id, id);
        Ok(())
    })
}

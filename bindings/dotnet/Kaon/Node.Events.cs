namespace Kaon;

public partial class Node
{
    public event Action<PointerEvent> PointerMove
    {
        add => Subscribe("pointermove", value);
        remove => Unsubscribe("pointermove", value);
    }

    public event Action<PointerEvent> PointerDown
    {
        add => Subscribe("pointerdown", value);
        remove => Unsubscribe("pointerdown", value);
    }

    public event Action<PointerEvent> PointerUp
    {
        add => Subscribe("pointerup", value);
        remove => Unsubscribe("pointerup", value);
    }

    public event Action<PointerEvent> PointerCancel
    {
        add => Subscribe("pointercancel", value);
        remove => Unsubscribe("pointercancel", value);
    }

    public event Action<PointerEvent> GotPointerCapture
    {
        add => Subscribe("gotpointercapture", value);
        remove => Unsubscribe("gotpointercapture", value);
    }

    public event Action<PointerEvent> LostPointerCapture
    {
        add => Subscribe("lostpointercapture", value);
        remove => Unsubscribe("lostpointercapture", value);
    }

    public event Action<PointerEvent> PointerEnter
    {
        add => Subscribe("pointerenter", value);
        remove => Unsubscribe("pointerenter", value);
    }

    public event Action<PointerEvent> PointerLeave
    {
        add => Subscribe("pointerleave", value);
        remove => Unsubscribe("pointerleave", value);
    }

    public event Action<PointerEvent> PointerOver
    {
        add => Subscribe("pointerover", value);
        remove => Unsubscribe("pointerover", value);
    }

    public event Action<PointerEvent> PointerOut
    {
        add => Subscribe("pointerout", value);
        remove => Unsubscribe("pointerout", value);
    }

    public event Action<MouseEvent> MouseMove
    {
        add => Subscribe("mousemove", value);
        remove => Unsubscribe("mousemove", value);
    }

    public event Action<MouseEvent> MouseDown
    {
        add => Subscribe("mousedown", value);
        remove => Unsubscribe("mousedown", value);
    }

    public event Action<MouseEvent> MouseUp
    {
        add => Subscribe("mouseup", value);
        remove => Unsubscribe("mouseup", value);
    }

    public event Action<MouseEvent> MouseEnter
    {
        add => Subscribe("mouseenter", value);
        remove => Unsubscribe("mouseenter", value);
    }

    public event Action<MouseEvent> MouseLeave
    {
        add => Subscribe("mouseleave", value);
        remove => Unsubscribe("mouseleave", value);
    }

    public event Action<MouseEvent> MouseOver
    {
        add => Subscribe("mouseover", value);
        remove => Unsubscribe("mouseover", value);
    }

    public event Action<MouseEvent> MouseOut
    {
        add => Subscribe("mouseout", value);
        remove => Unsubscribe("mouseout", value);
    }

    public event Action<MouseEvent> TouchStart
    {
        add => Subscribe("touchstart", value);
        remove => Unsubscribe("touchstart", value);
    }

    public event Action<MouseEvent> TouchMove
    {
        add => Subscribe("touchmove", value);
        remove => Unsubscribe("touchmove", value);
    }

    public event Action<MouseEvent> TouchEnd
    {
        add => Subscribe("touchend", value);
        remove => Unsubscribe("touchend", value);
    }

    public event Action<MouseEvent> TouchCancel
    {
        add => Subscribe("touchcancel", value);
        remove => Unsubscribe("touchcancel", value);
    }

    public event Action<Event> Scroll
    {
        add => Subscribe("scroll", value);
        remove => Unsubscribe("scroll", value);
    }

    public event Action<Event> ScrollEnd
    {
        add => Subscribe("scrollend", value);
        remove => Unsubscribe("scrollend", value);
    }

    public event Action<MouseEvent> Wheel
    {
        add => Subscribe("wheel", value);
        remove => Unsubscribe("wheel", value);
    }

    public event Action<Event> Resize
    {
        add => Subscribe("resize", value);
        remove => Unsubscribe("resize", value);
    }

    public event Action<Event> WindowResize
    {
        add => Subscribe("windowresize", value);
        remove => Unsubscribe("windowresize", value);
    }

    public event Action<MouseEvent> Click
    {
        add => Subscribe("click", value);
        remove => Unsubscribe("click", value);
    }

    public event Action<MouseEvent> AuxClick
    {
        add => Subscribe("auxclick", value);
        remove => Unsubscribe("auxclick", value);
    }

    public event Action<MouseEvent> ContextMenu
    {
        add => Subscribe("contextmenu", value);
        remove => Unsubscribe("contextmenu", value);
    }

    public event Action<MouseEvent> DoubleClick
    {
        add => Subscribe("dblclick", value);
        remove => Unsubscribe("dblclick", value);
    }

    public event Action<KeyboardEvent> KeyPress
    {
        add => Subscribe("keypress", value);
        remove => Unsubscribe("keypress", value);
    }

    public event Action<KeyboardEvent> KeyDown
    {
        add => Subscribe("keydown", value);
        remove => Unsubscribe("keydown", value);
    }

    public event Action<KeyboardEvent> KeyUp
    {
        add => Subscribe("keyup", value);
        remove => Unsubscribe("keyup", value);
    }

    public event Action<InputEvent> BeforeInput
    {
        add => Subscribe("beforeinput", value);
        remove => Unsubscribe("beforeinput", value);
    }

    public event Action<Event> Copy
    {
        add => Subscribe("copy", value);
        remove => Unsubscribe("copy", value);
    }

    public event Action<Event> Cut
    {
        add => Subscribe("cut", value);
        remove => Unsubscribe("cut", value);
    }

    public event Action<Event> Paste
    {
        add => Subscribe("paste", value);
        remove => Unsubscribe("paste", value);
    }

    public event Action<InputEvent> Input
    {
        add => Subscribe("input", value);
        remove => Unsubscribe("input", value);
    }

    public event Action<InputEvent> Change
    {
        add => Subscribe("change", value);
        remove => Unsubscribe("change", value);
    }

    public event Action<Event> Select
    {
        add => Subscribe("select", value);
        remove => Unsubscribe("select", value);
    }

    public event Action<Event> SelectStart
    {
        add => Subscribe("selectstart", value);
        remove => Unsubscribe("selectstart", value);
    }

    public event Action<Event> WindowFocus
    {
        add => Subscribe("windowfocus", value);
        remove => Unsubscribe("windowfocus", value);
    }

    public event Action<Event> WindowBlur
    {
        add => Subscribe("windowblur", value);
        remove => Unsubscribe("windowblur", value);
    }

    public event Action<Event> SelectionChange
    {
        add => Subscribe("selectionchange", value);
        remove => Unsubscribe("selectionchange", value);
    }

    public event Action<InputEvent> Composition
    {
        add => Subscribe("composition", value);
        remove => Unsubscribe("composition", value);
    }

    public event Action<InputEvent> CompositionStart
    {
        add => Subscribe("compositionstart", value);
        remove => Unsubscribe("compositionstart", value);
    }

    public event Action<InputEvent> CompositionUpdate
    {
        add => Subscribe("compositionupdate", value);
        remove => Unsubscribe("compositionupdate", value);
    }

    public event Action<InputEvent> CompositionEnd
    {
        add => Subscribe("compositionend", value);
        remove => Unsubscribe("compositionend", value);
    }

    public event Action<FocusEvent> Focused
    {
        add => Subscribe("focus", value);
        remove => Unsubscribe("focus", value);
    }

    public event Action<FocusEvent> Blurred
    {
        add => Subscribe("blur", value);
        remove => Unsubscribe("blur", value);
    }

    public event Action<FocusEvent> FocusIn
    {
        add => Subscribe("focusin", value);
        remove => Unsubscribe("focusin", value);
    }

    public event Action<FocusEvent> FocusOut
    {
        add => Subscribe("focusout", value);
        remove => Unsubscribe("focusout", value);
    }

    public event Action<MouseEvent> DragEnter
    {
        add => Subscribe("dragenter", value);
        remove => Unsubscribe("dragenter", value);
    }

    public event Action<MouseEvent> DragOver
    {
        add => Subscribe("dragover", value);
        remove => Unsubscribe("dragover", value);
    }

    public event Action<MouseEvent> DragLeave
    {
        add => Subscribe("dragleave", value);
        remove => Unsubscribe("dragleave", value);
    }

    public event Action<MouseEvent> Drop
    {
        add => Subscribe("drop", value);
        remove => Unsubscribe("drop", value);
    }

    public event Action<Event> AnimationStart
    {
        add => Subscribe("animationstart", value);
        remove => Unsubscribe("animationstart", value);
    }

    public event Action<Event> AnimationIteration
    {
        add => Subscribe("animationiteration", value);
        remove => Unsubscribe("animationiteration", value);
    }

    public event Action<Event> AnimationEnd
    {
        add => Subscribe("animationend", value);
        remove => Unsubscribe("animationend", value);
    }

    public event Action<Event> AnimationCancel
    {
        add => Subscribe("animationcancel", value);
        remove => Unsubscribe("animationcancel", value);
    }

    public event Action<Event> TransitionRun
    {
        add => Subscribe("transitionrun", value);
        remove => Unsubscribe("transitionrun", value);
    }

    public event Action<Event> TransitionStart
    {
        add => Subscribe("transitionstart", value);
        remove => Unsubscribe("transitionstart", value);
    }

    public event Action<Event> TransitionEnd
    {
        add => Subscribe("transitionend", value);
        remove => Unsubscribe("transitionend", value);
    }

    public event Action<Event> TransitionCancel
    {
        add => Subscribe("transitioncancel", value);
        remove => Unsubscribe("transitioncancel", value);
    }

    public event Action<Event> Submitting
    {
        add => Subscribe("submit", value);
        remove => Unsubscribe("submit", value);
    }

    public event Action<Event> Resetting
    {
        add => Subscribe("reset", value);
        remove => Unsubscribe("reset", value);
    }

    public event Action<Event> Load
    {
        add => Subscribe("load", value);
        remove => Unsubscribe("load", value);
    }

    public event Action<Event> Error
    {
        add => Subscribe("error", value);
        remove => Unsubscribe("error", value);
    }

    public event Action<Event> AppleKeyBinding
    {
        add => Subscribe("applekeybinding", value);
        remove => Unsubscribe("applekeybinding", value);
    }
}

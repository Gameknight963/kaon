namespace Kaon;

public enum EventPhase { Capture = 1, Target, Bubble }

/// <summary>Event data is a snapshot. Cancellation and propagation controls
/// are available only during the synchronous portion of the handler.</summary>
public class Event
{
    private int _activeThread = Environment.CurrentManagedThreadId;
    private bool _stop;
    private bool _immediate;

    public string Type { get; }
    public Node Target { get; }
    public Node CurrentTarget { get; }
    public EventPhase Phase { get; }
    public bool Bubbles { get; }
    public bool Cancelable { get; }
    public bool DefaultPrevented { get; private set; }
    public object? Data { get; }

    internal unsafe Event(KaonEvent* e, Node current, string type)
    {
        Type = type;
        CurrentTarget = current;
        Document document = current.OwnerDocument;
        NodeHandle target = Native.KaonEvent_GetTarget(e);
        // An earlier listener may already have destroyed the target.
        Target = target == current.Handle ? current :
            document.Resolve(target) ?? new Node(document, target, NodeType.Invalid);
        Phase = Native.KaonEvent_GetPhase(e);
        Bubbles = Native.KaonEvent_Bubbles(e) != 0;
        Cancelable = Native.KaonEvent_IsCancelable(e) != 0;
        DefaultPrevented = Native.KaonEvent_DefaultPrevented(e) != 0;
        Data = document.Application.GetPayload(e);
    }

    private void CheckActive()
    {
        if (_activeThread != Environment.CurrentManagedThreadId)
            throw new InvalidOperationException("Event controls are only valid inside the synchronous callback.");
    }

    public void PreventDefault()
    {
        CheckActive();
        if (Cancelable)
            DefaultPrevented = true;
    }

    public void StopPropagation()
    {
        CheckActive();
        _stop = true;
    }

    public void StopImmediatePropagation()
    {
        CheckActive();
        _immediate = true;
    }

    // The native pointer stays in the trampoline. No event instance stores it.
    internal unsafe void Finish(KaonEvent* e)
    {
        _activeThread = 0;
        if (DefaultPrevented)
            Native.KaonEvent_PreventDefault(e);
        if (_immediate)
            Native.KaonEvent_StopImmediatePropagation(e);
        else if (_stop)
            Native.KaonEvent_StopPropagation(e);
    }

    internal static unsafe Event Snapshot(KaonEvent* e, Node current, string type) => type switch
    {
        "pointermove" or "pointerdown" or "pointerup" or "pointercancel" or
        "gotpointercapture" or "lostpointercapture" or "pointerenter" or
        "pointerleave" or "pointerover" or "pointerout" => new PointerEvent(e, current, type),
        "mousemove" or "mousedown" or "mouseup" or "mouseenter" or "mouseleave" or
        "mouseover" or "mouseout" or "click" or "auxclick" or "contextmenu" or
        "dblclick" or "wheel" or "dragenter" or "dragover" or "dragleave" or "drop" or
        "touchstart" or "touchmove" or "touchend" or "touchcancel" => new MouseEvent(e, current, type),
        "keydown" or "keyup" or "keypress" => new KeyboardEvent(e, current, type),
        "input" or "change" or "beforeinput" or "composition" or "compositionstart" or
        "compositionupdate" or "compositionend" => new InputEvent(e, current, type),
        "focus" or "blur" or "focusin" or "focusout" => new FocusEvent(e, current, type),
        _ => new Event(e, current, type)
    };
}

public class MouseEvent : Event
{
    public float ClientX { get; }
    public float ClientY { get; }
    public int Button { get; }

    internal unsafe MouseEvent(KaonEvent* e, Node current, string type) : base(e, current, type)
    {
        ClientX = Native.KaonMouseEvent_GetClientX(e);
        ClientY = Native.KaonMouseEvent_GetClientY(e);
        Button = Native.KaonMouseEvent_GetButton(e);
    }
}

public sealed class PointerEvent : MouseEvent
{
    internal unsafe PointerEvent(KaonEvent* e, Node current, string type) : base(e, current, type) { }
}

public sealed class KeyboardEvent : Event
{
    public string? Key { get; }
    public string? Code { get; }
    public bool Repeat { get; }

    internal unsafe KeyboardEvent(KaonEvent* e, Node current, string type) : base(e, current, type)
    {
        Key = Utf8.Decode(Native.KaonKeyboardEvent_GetKey(e));
        Code = Utf8.Decode(Native.KaonKeyboardEvent_GetCode(e));
        Repeat = Native.KaonKeyboardEvent_IsRepeat(e) != 0;
    }
}

public sealed class InputEvent : Event
{
    public string? InputData { get; }
    public string? Value { get; }

    internal unsafe InputEvent(KaonEvent* e, Node current, string type) : base(e, current, type)
    {
        InputData = Utf8.Decode(Native.KaonInputEvent_GetData(e));
        Value = Utf8.Decode(Native.KaonInputEvent_GetValue(e));
    }
}

public sealed class FocusEvent : Event
{
    internal unsafe FocusEvent(KaonEvent* e, Node current, string type) : base(e, current, type) { }
}

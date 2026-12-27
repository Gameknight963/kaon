namespace Kaon;

public sealed class FormElement : Element
{
    internal FormElement(Document document, NodeHandle handle) : base(document, handle) { }

    /// <summary>Restores the defaults of owned controls. Returns false if the reset event was canceled.</summary>
    public unsafe bool Reset() => OwnerDocument.Application.DispatchForm(this, &Native.KaonFormElement_Reset);

    /// <summary>Dispatches a submit event. Returns false if a listener canceled submission.</summary>
    public unsafe bool RequestSubmit() => OwnerDocument.Application.DispatchForm(this, &Native.KaonFormElement_RequestSubmit);

    /// <summary>Submits directly, bypassing the submit event.</summary>
    public void Submit()
    {
        OwnerDocument.Application.CheckThread();
        Native.KaonFormElement_Submit(Handle).Check();
    }
}

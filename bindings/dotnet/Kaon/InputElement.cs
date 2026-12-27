namespace Kaon;

public sealed class InputElement : TextControlElement
{
    internal InputElement(Document document, NodeHandle handle) : base(document, handle) { }

    public string Type
    {
        get => GetAttribute("type")?.ToLowerInvariant() is { Length: > 0 } type ? type : "text";
        set => SetAttribute("type", value);
    }

    public override unsafe string Value
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.InputValue)
                ?? throw new InvalidOperationException("Could not read the value.");
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonInputElement_SetValue(Handle, bytes).Check();
        }
    }

    public override unsafe string DefaultValue
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.InputDefaultValue)
                ?? throw new InvalidOperationException("Could not read the default value.");
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonInputElement_SetDefaultValue(Handle, bytes).Check();
        }
    }

    /// <summary>The live state of a checkbox or radio button.</summary>
    public unsafe bool Checked
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int value;
            Native.KaonInputElement_GetChecked(Handle, &value).Check();
            return value != 0;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonInputElement_SetChecked(Handle, value ? 1 : 0).Check();
        }
    }

    public unsafe bool DefaultChecked
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int value;
            Native.KaonInputElement_GetDefaultChecked(Handle, &value).Check();
            return value != 0;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonInputElement_SetDefaultChecked(Handle, value ? 1 : 0).Check();
        }
    }
}

public sealed class TextAreaElement : TextControlElement
{
    internal TextAreaElement(Document document, NodeHandle handle) : base(document, handle) { }

    public override unsafe string Value
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.TextAreaValue)
                ?? throw new InvalidOperationException("Could not read the value.");
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonTextAreaElement_SetValue(Handle, bytes).Check();
        }
    }

    public override unsafe string DefaultValue
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.TextAreaDefaultValue)
                ?? throw new InvalidOperationException("Could not read the default value.");
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonTextAreaElement_SetDefaultValue(Handle, bytes).Check();
            DetachChildren();
        }
    }
}

public sealed class ButtonElement : FormControlElement
{
    internal ButtonElement(Document document, NodeHandle handle) : base(document, handle) { }

    public string Type
    {
        get => GetAttribute("type")?.ToLowerInvariant() is { Length: > 0 } type ? type : "submit";
        set => SetAttribute("type", value);
    }

    public override string Value
    {
        get => GetAttribute("value") ?? "";
        set => SetAttribute("value", value);
    }
}

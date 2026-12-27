namespace Kaon;

public sealed class SelectElement : FormControlElement
{
    internal SelectElement(Document document, NodeHandle handle) : base(document, handle) { }

    public override unsafe string Value
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.SelectValue)
                ?? throw new InvalidOperationException("Could not read the value.");
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonSelectElement_SetValue(Handle, bytes).Check();
        }
    }

    public unsafe bool Multiple
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int value;
            Native.KaonSelectElement_GetMultiple(Handle, &value).Check();
            return value != 0;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonSelectElement_SetMultiple(Handle, value ? 1 : 0).Check();
        }
    }

    public unsafe int Length
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int length;
            Native.KaonSelectElement_GetLength(Handle, &length).Check();
            return length;
        }
    }

    public OptionElement? GetOption(int index)
    {
        CheckAlive();
        return (OptionElement?)OwnerDocument.Resolve(Native.KaonSelectElement_GetOption(Handle, index));
    }

    /// <summary>Index of the first selected option, or -1 for no selection.</summary>
    public unsafe int SelectedIndex
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int index;
            Native.KaonSelectElement_GetSelectedIndex(Handle, &index).Check();
            return index;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonSelectElement_SetSelectedIndex(Handle, value).Check();
        }
    }
}

public sealed class OptionElement : Element
{
    internal OptionElement(Document document, NodeHandle handle) : base(document, handle) { }

    public FormElement? Form
    {
        get
        {
            CheckAlive();
            return (FormElement?)OwnerDocument.Resolve(Native.KaonFormControl_GetForm(Handle));
        }
    }

    public unsafe string Value
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.OptionValue)
                ?? throw new InvalidOperationException("Could not read the value.");
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonOptionElement_SetValue(Handle, bytes).Check();
        }
    }

    public unsafe bool Disabled
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int value;
            Native.KaonFormControl_GetDisabled(Handle, &value).Check();
            return value != 0;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonFormControl_SetDisabled(Handle, value ? 1 : 0).Check();
        }
    }

    public unsafe bool Selected
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int value;
            Native.KaonOptionElement_GetSelected(Handle, &value).Check();
            return value != 0;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonOptionElement_SetSelected(Handle, value ? 1 : 0).Check();
        }
    }

    public unsafe bool DefaultSelected
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int value;
            Native.KaonOptionElement_GetDefaultSelected(Handle, &value).Check();
            return value != 0;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonOptionElement_SetDefaultSelected(Handle, value ? 1 : 0).Check();
        }
    }
}

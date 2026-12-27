namespace Kaon;

public abstract class FormControlElement : Element
{
    internal FormControlElement(Document document, NodeHandle handle) : base(document, handle) { }

    public FormElement? Form
    {
        get
        {
            CheckAlive();
            return (FormElement?)OwnerDocument.Resolve(Native.KaonFormControl_GetForm(Handle));
        }
    }

    public string Name
    {
        get => GetAttribute("name") ?? "";
        set => SetAttribute("name", value);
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

    public abstract string Value { get; set; }
}

public abstract class TextControlElement : FormControlElement
{
    internal TextControlElement(Document document, NodeHandle handle) : base(document, handle) { }

    public abstract string DefaultValue { get; set; }

    public unsafe bool ReadOnly
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            int value;
            Native.KaonTextControl_GetReadOnly(Handle, &value).Check();
            return value != 0;
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Native.KaonTextControl_SetReadOnly(Handle, value ? 1 : 0).Check();
        }
    }

    /// <summary>UTF-16 offsets, as in a .NET string. Available only on controls that support text selection.</summary>
    public unsafe (int Start, int End) GetSelection()
    {
        OwnerDocument.Application.CheckThread();
        nuint start;
        nuint end;
        Native.KaonTextControl_GetSelection(Handle, TextUnit.Utf16, &start, &end).Check();
        return (checked((int)start), checked((int)end));
    }

    public int SelectionStart
    {
        get => GetSelection().Start;
        set => SetSelectionRange(value, Math.Max(value, SelectionEnd));
    }

    public int SelectionEnd
    {
        get => GetSelection().End;
        set => SetSelectionRange(SelectionStart, value);
    }

    public void SetSelectionRange(int start, int end)
    {
        OwnerDocument.Application.CheckThread();
        ArgumentOutOfRangeException.ThrowIfNegative(start);
        ArgumentOutOfRangeException.ThrowIfNegative(end);
        Native.KaonTextControl_SetSelectionRange(Handle, TextUnit.Utf16, (nuint)start, (nuint)end).Check();
    }

    public void SelectAll()
    {
        OwnerDocument.Application.CheckThread();
        Native.KaonTextControl_SelectAll(Handle).Check();
    }
}

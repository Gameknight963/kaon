namespace Kaon;

public partial class Element : Node
{
    private ClassList? _classList;

    public ClassList ClassList => _classList ??= new(this);

    internal Element(Document document, NodeHandle handle) : base(document, handle, NodeType.Element) { }

    public unsafe string TagName
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.TagName)
                ?? throw new InvalidOperationException("Could not read tag name.");
        }
    }

    public void Focus()
    {
        OwnerDocument.Application.CheckThread();
        Native.KaonElement_Focus(Handle).Check();
    }

    public void Blur()
    {
        OwnerDocument.Application.CheckThread();
        Native.KaonElement_Blur(Handle).Check();
    }

    /// <summary>Returns the first match if it is a T, otherwise null.</summary>
    public T? QuerySelector<T>(string selector) where T : Element => QuerySelector(selector) as T;

    public unsafe Element? QuerySelector(string selector)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(selector, stackalloc byte[Utf8.BufferSize]))
            return (Element?)OwnerDocument.Resolve(Native.KaonElement_QuerySelector(Handle, bytes));
    }

    /// <summary>Returns a snapshot of matching descendants in tree order.</summary>
    public IReadOnlyList<Element> QuerySelectorAll(string selector) => QuerySelectorAll<Element>(selector);

    /// <summary>Includes only matching descendants of type T, in tree order.</summary>
    public IReadOnlyList<T> QuerySelectorAll<T>(string selector) where T : Element =>
        OwnerDocument.QuerySelectorAll<T>(selector, this);

    public unsafe bool Matches(string selector)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(selector, stackalloc byte[Utf8.BufferSize]))
            return Native.KaonElement_Matches(Handle, bytes) != 0;
    }

    public T? Closest<T>(string selector) where T : Element => Closest(selector) as T;

    /// <summary>Tests this element first, then each ancestor up to the root.</summary>
    public unsafe Element? Closest(string selector)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(selector, stackalloc byte[Utf8.BufferSize]))
            return (Element?)OwnerDocument.Resolve(Native.KaonElement_Closest(Handle, bytes));
    }

    public unsafe bool HasAttribute(string name)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
            return Native.KaonElement_HasAttribute(Handle, bytes) != 0;
    }

    public unsafe string? GetAttribute(string name)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
            return Utf8.Read(Handle, StringProperty.Attribute, bytes);
    }

    public unsafe void SetAttribute(string name, string value)
    {
        OwnerDocument.Application.CheckThread();
        fixed (byte* key = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
        fixed (byte* text = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
            Native.KaonElement_SetAttribute(Handle, key, text).Check();
    }

    public unsafe void RemoveAttribute(string name)
    {
        OwnerDocument.Application.CheckThread();
        fixed (byte* bytes = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
            Native.KaonElement_RemoveAttribute(Handle, bytes).Check();
    }
}

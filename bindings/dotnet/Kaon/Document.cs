using System.Diagnostics.CodeAnalysis;

namespace Kaon;

public sealed partial class Document
{
    private readonly DocumentHandle _handle;
    private readonly Dictionary<ulong, WeakReference<Node>> _nodes = new();
    private int _nextSweep = 128;

    public Window Window { get; }
    internal Application Application => Window.Application;

    internal Document(Window window, DocumentHandle handle)
    {
        Window = window;
        _handle = handle;
    }

    public Element DocumentElement
    {
        get
        {
            CheckAlive();
            return (Element?)Resolve(Native.KaonDocument_GetDocumentElement(_handle))
                ?? throw new InvalidOperationException("The document has no root element.");
        }
    }

    public Element Body
    {
        get
        {
            CheckAlive();
            return (Element?)Resolve(Native.KaonDocument_GetBody(_handle))
                ?? throw new InvalidOperationException("The document has no body.");
        }
    }

    public Element? ActiveElement
    {
        get
        {
            CheckAlive();
            return (Element?)Resolve(Native.KaonDocument_GetActiveElement(_handle));
        }
    }

    /// <summary>Returns null if the ID is missing or the element has a different type.</summary>
    public T? GetElementById<T>(string id) where T : Element => GetElementById(id) as T;

    public bool TryGetElementById<T>(string id, [NotNullWhen(true)] out T? element) where T : Element
    {
        element = GetElementById<T>(id);
        return element != null;
    }

    public unsafe Element? GetElementById(string id)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(id, stackalloc byte[Utf8.BufferSize]))
            return (Element?)Resolve(Native.KaonDocument_GetElementById(_handle, bytes));
    }

    /// <summary>Returns the first match if it is a T, otherwise null.</summary>
    public T? QuerySelector<T>(string selector) where T : Element => QuerySelector(selector) as T;

    public unsafe Element? QuerySelector(string selector)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(selector, stackalloc byte[Utf8.BufferSize]))
            return (Element?)Resolve(Native.KaonDocument_QuerySelector(_handle, bytes));
    }

    /// <summary>Returns a snapshot of matching elements in document order.</summary>
    public IReadOnlyList<Element> QuerySelectorAll(string selector) => QuerySelectorAll<Element>(selector);

    /// <summary>Includes only matches of type T, in document order.</summary>
    public IReadOnlyList<T> QuerySelectorAll<T>(string selector) where T : Element =>
        QuerySelectorAll<T>(selector, null);

    internal unsafe IReadOnlyList<T> QuerySelectorAll<T>(string selector, Element? scope) where T : Element
    {
        if (scope == null)
            CheckAlive();
        else
            scope.CheckAlive();

        NodeHandle* handles;
        nuint count;
        fixed (byte* bytes = Utf8.Encode(selector, stackalloc byte[Utf8.BufferSize]))
            count = scope == null
                ? Native.KaonDocument_QuerySelectorAllAlloc(_handle, bytes, &handles)
                : Native.KaonElement_QuerySelectorAllAlloc(scope.Handle, bytes, &handles);

        if (count == nuint.MaxValue)
            throw new InvalidOperationException("Could not query elements.");
        if (count == 0)
            return [];

        try
        {
            List<T> matches = new(checked((int)count));
            for (nuint i = 0; i < count; i++)
                if (Resolve(handles[i]) is T match)
                    matches.Add(match);
            return matches;
        }
        finally
        {
            Native.Kaon_Free(handles);
        }
    }

    public T CreateElement<T>() where T : Element
    {
        string tagName = typeof(T) switch
        {
            Type type when type == typeof(InputElement) => "input",
            Type type when type == typeof(TextAreaElement) => "textarea",
            Type type when type == typeof(ButtonElement) => "button",
            Type type when type == typeof(SelectElement) => "select",
            Type type when type == typeof(OptionElement) => "option",
            Type type when type == typeof(FormElement) => "form",
            _ => throw new ArgumentException("This element type needs an explicit tag name.", nameof(T))
        };
        return (T)CreateElement(tagName);
    }

    public unsafe Element CreateElement(string tagName)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(tagName, stackalloc byte[Utf8.BufferSize]))
            return (Element?)Resolve(Native.KaonDocument_CreateElement(_handle, bytes))
                ?? throw new ArgumentException("Invalid element name.", nameof(tagName));
    }

    public unsafe Text CreateTextNode(string text)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(text, stackalloc byte[Utf8.BufferSize]))
            return (Text?)Resolve(Native.KaonDocument_CreateTextNode(_handle, bytes))
                ?? throw new InvalidOperationException("Could not create text node.");
    }

    internal void CheckAlive()
    {
        ObjectDisposedException.ThrowIf(Window.IsClosed || Window.Document != this, this);
        SweepDetached();
    }

    // Blitz versioned IDs are unique within this document. Reuse a live wrapper
    // without keeping every node ever visited alive for the whole window.
    internal Node? Resolve(NodeHandle handle)
    {
        Node? node = ResolveOne(handle, out bool created);
        Node? current = node;
        // Walk iteratively so deep markup cannot overflow the managed stack.
        while (created && current != null)
        {
            NodeHandle parentHandle = Native.KaonNode_GetParent(current.Handle);
            Node? parent = ResolveOne(parentHandle, out created);
            if (parent == null && Native.KaonNode_IsConnected(current.Handle) != 0)
                _root = current;
            else
                current.AttachTo(parent);
            current = parent;
        }
        return node;
    }

    private Node? ResolveOne(NodeHandle handle, out bool created)
    {
        created = false;
        if (handle.Id == 0)
            return null;
        if (handle.Document != _handle)
            throw new InvalidOperationException("The handle belongs to another document.");
        if (_nodes.TryGetValue(handle.Id, out WeakReference<Node>? reference) &&
            reference.TryGetTarget(out Node? existing))
            return existing;

        Node? node = Native.KaonNode_GetType(handle) switch
        {
            NodeType.Element => Native.KaonElement_GetKind(handle) switch
            {
                ElementKind.Input => new InputElement(this, handle),
                ElementKind.TextArea => new TextAreaElement(this, handle),
                ElementKind.Button => new ButtonElement(this, handle),
                ElementKind.Select => new SelectElement(this, handle),
                ElementKind.Option => new OptionElement(this, handle),
                ElementKind.Form => new FormElement(this, handle),
                _ => new Element(this, handle)
            },
            NodeType.Text => new Text(this, handle),
            _ => null
        };
        if (node == null)
            return null;

        if (_nodes.Count >= _nextSweep)
        {
            foreach (KeyValuePair<ulong, WeakReference<Node>> entry in _nodes)
                if (!entry.Value.TryGetTarget(out _))
                    _nodes.Remove(entry.Key);
            _nextSweep = Math.Max(128, _nodes.Count * 2);
        }
        created = true;
        _nodes[handle.Id] = new(node);
        return node;
    }
}

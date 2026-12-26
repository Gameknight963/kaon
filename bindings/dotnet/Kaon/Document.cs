namespace Kaon;

public sealed class Document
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

    public unsafe Element? GetElementById(string id)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(id, stackalloc byte[Utf8.BufferSize]))
            return (Element?)Resolve(Native.KaonDocument_GetElementById(_handle, bytes));
    }

    public unsafe Element? QuerySelector(string selector)
    {
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(selector, stackalloc byte[Utf8.BufferSize]))
            return (Element?)Resolve(Native.KaonDocument_QuerySelector(_handle, bytes));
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

    internal void CheckAlive() => ObjectDisposedException.ThrowIf(Window.IsClosed, this);

    // Blitz versioned IDs are unique within this document. Reuse a live wrapper
    // without keeping every node ever visited alive for the whole window.
    internal Node? Resolve(NodeHandle handle)
    {
        if (handle.Id == 0)
            return null;
        if (handle.Document != _handle)
            throw new InvalidOperationException("The handle belongs to another document.");
        if (_nodes.TryGetValue(handle.Id, out WeakReference<Node>? reference) &&
            reference.TryGetTarget(out Node? existing))
            return existing;

        Node? node = Native.KaonNode_GetType(handle) switch
        {
            NodeType.Element => new Element(this, handle),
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
        _nodes[handle.Id] = new(node);
        return node;
    }
}

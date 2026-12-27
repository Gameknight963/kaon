using System.Collections;

namespace Kaon;

public sealed partial class Document
{
    // Materialized wrappers mirror the native tree. Keeping either end of an
    // edge alive preserves identity and handlers across detach and reattach.
    private Node? _root;
    private readonly Dictionary<NodeHandle, WeakReference<Node>> _detached = new();
    private int _collection = GC.CollectionCount(0);

    internal void Detached(Node root) => _detached[root.Handle] = new(root);
    internal void Attached(Node root) => _detached.Remove(root.Handle);

    // Native destruction and any resulting callbacks belong to the UI thread.
    // Check after a GC, never from a finalizer or concurrent worker.
    internal void SweepDetached()
    {
        int collection = GC.CollectionCount(0);
        if (_collection == collection)
            return;
        _collection = collection;
        foreach (KeyValuePair<NodeHandle, WeakReference<Node>> entry in _detached)
        {
            if (entry.Value.TryGetTarget(out _))
                continue;
            _detached.Remove(entry.Key);
            Result result = Native.KaonNode_Destroy(entry.Key);
            if (result != Result.InvalidHandle)
                result.Check();
        }
    }

    internal void ReleaseTree()
    {
        _root = null;
        _nodes.Clear();
        _detached.Clear();
    }

    public Element? Head => QuerySelector("html > head");
}

internal sealed class LiveChildren<T>(Node parent, bool elements) : IReadOnlyList<T> where T : Node
{
    public int Count
    {
        get
        {
            parent.CheckAlive();
            return checked((int)(elements
                ? Native.KaonElement_GetChildElementCount(parent.Handle)
                : Native.KaonNode_GetChildNodeCount(parent.Handle)));
        }
    }

    public T this[int index]
    {
        get
        {
            ArgumentOutOfRangeException.ThrowIfNegative(index);
            parent.CheckAlive();
            NodeHandle handle = elements
                ? Native.KaonElement_GetChild(parent.Handle, (nuint)index)
                : Native.KaonNode_GetChildNode(parent.Handle, (nuint)index);
            return parent.OwnerDocument.Resolve(handle) as T ?? throw new ArgumentOutOfRangeException(nameof(index));
        }
    }

    public IEnumerator<T> GetEnumerator()
    {
        for (int i = 0; i < Count; ++i)
            yield return this[i];
    }

    IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
}

public partial class Node
{
    private Node? _treeParent;
    private HashSet<Node>? _observedChildren;
    private LiveChildren<Node>? _children;

    internal void Unlink()
    {
        if (_treeParent == null)
            OwnerDocument.Attached(this);
        else
            _treeParent._observedChildren!.Remove(this);
        _treeParent = null;
    }

    internal void AttachTo(Node? parent)
    {
        Unlink();
        _treeParent = parent;
        if (parent == null)
            OwnerDocument.Detached(this);
        else
            (parent._observedChildren ??= new()).Add(this);
    }

    internal void DetachChildren()
    {
        if (_observedChildren == null)
            return;
        foreach (Node child in _observedChildren)
        {
            child._treeParent = null;
            OwnerDocument.Detached(child);
        }
        _observedChildren.Clear();
    }

    public IReadOnlyList<Node> ChildNodes => _children ??= new(this, false);
    public Element? ParentElement => Parent as Element;
    public Node? FirstChild => Related(Native.KaonNode_GetFirstChild);
    public Node? LastChild => Related(Native.KaonNode_GetLastChild);
    public Node? PreviousSibling => Related(Native.KaonNode_GetPreviousSibling);
    public Node? NextSibling => Related(Native.KaonNode_GetNextSibling);
    public Element? PreviousElementSibling => (Element?)Related(Native.KaonNode_GetPreviousElementSibling);
    public Element? NextElementSibling => (Element?)Related(Native.KaonNode_GetNextElementSibling);

    internal Node? Related(Func<NodeHandle, NodeHandle> lookup)
    {
        CheckAlive();
        return OwnerDocument.Resolve(lookup(Handle));
    }

    public bool IsConnected
    {
        get
        {
            CheckAlive();
            return Native.KaonNode_IsConnected(Handle) != 0;
        }
    }

    public bool Contains(Node? other)
    {
        CheckAlive();
        return other != null && Native.KaonNode_Contains(Handle, other.Handle) != 0;
    }

    public Node CloneNode(bool deep = false)
    {
        CheckAlive();
        return OwnerDocument.Resolve(Native.KaonNode_CloneNode(Handle, deep ? 1 : 0))
            ?? throw new InvalidOperationException("Could not clone the node.");
    }

    public Node InsertBefore(Node child, Node? reference)
    {
        ArgumentNullException.ThrowIfNull(child);
        CheckAlive();
        Native.KaonNode_InsertBefore(Handle, child.Handle, reference?.Handle ?? default).Check();
        child.AttachTo(this);
        return child;
    }

    public Node ReplaceChild(Node child, Node oldChild)
    {
        ArgumentNullException.ThrowIfNull(child);
        ArgumentNullException.ThrowIfNull(oldChild);
        CheckAlive();
        Native.KaonNode_ReplaceChild(Handle, child.Handle, oldChild.Handle).Check();
        if (child != oldChild)
        {
            oldChild.AttachTo(null);
            child.AttachTo(this);
        }
        return oldChild;
    }

    public Node RemoveChild(Node child)
    {
        ArgumentNullException.ThrowIfNull(child);
        CheckAlive();
        Native.KaonNode_RemoveChild(Handle, child.Handle).Check();
        child.AttachTo(null);
        return child;
    }

    public unsafe void ReplaceChildren(params ReadOnlySpan<Node> children)
    {
        CheckAlive();
        Span<NodeHandle> handles = children.Length <= 32
            ? stackalloc NodeHandle[children.Length] : new NodeHandle[children.Length];
        for (int i = 0; i < children.Length; ++i)
        {
            ArgumentNullException.ThrowIfNull(children[i]);
            handles[i] = children[i].Handle;
        }
        fixed (NodeHandle* data = handles)
            Native.KaonNode_ReplaceChildren(Handle, data, (nuint)children.Length).Check();
        DetachChildren();
        foreach (Node child in children)
            child.AttachTo(this);
    }

    public void Append(Node child) => AppendChild(child);
    public void Prepend(Node child) => InsertBefore(child, FirstChild);
    public void Append(string text) => AppendChild(OwnerDocument.CreateTextNode(text));
    public void Prepend(string text) => Prepend(OwnerDocument.CreateTextNode(text));
    public void Before(Node child) => Parent?.InsertBefore(child, this);
    public void After(Node child)
    {
        if (child != this)
            Parent?.InsertBefore(child, NextSibling);
    }
    public void ReplaceWith(Node child) => Parent?.ReplaceChild(child, this);
}

public partial class Element
{
    private LiveChildren<Element>? _elements;
    public IReadOnlyList<Element> Children => _elements ??= new(this, true);
    public int ChildElementCount => Children.Count;
    public Element? FirstElementChild => (Element?)Related(Native.KaonElement_GetFirstElementChild);
    public Element? LastElementChild => (Element?)Related(Native.KaonElement_GetLastElementChild);
    public string Id
    {
        get => GetAttribute("id") ?? "";
        set => SetAttribute("id", value);
    }
    public string ClassName
    {
        get => GetAttribute("class") ?? "";
        set => SetAttribute("class", value);
    }

    public unsafe string InnerHtml
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.InnerHtml) ?? throw new InvalidOperationException("Could not read HTML.");
        }
        set
        {
            CheckAlive();
            fixed (byte* html = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonElement_SetInnerHtml(Handle, html).Check();
            DetachChildren();
        }
    }

    public unsafe string OuterHtml
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.OuterHtml) ?? throw new InvalidOperationException("Could not read HTML.");
        }
    }
}

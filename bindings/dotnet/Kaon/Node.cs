namespace Kaon;

public enum NodeType { Invalid = 0, Element = 1, Text = 3 }

public partial class Node
{
    internal NodeHandle Handle { get; }
    public Document OwnerDocument { get; }
    public NodeType NodeType { get; }

    internal Node(Document ownerDocument, NodeHandle handle, NodeType type)
    {
        Handle = handle;
        OwnerDocument = ownerDocument;
        NodeType = type;
    }

    public bool IsValid
    {
        get
        {
            OwnerDocument.Application.CheckThread();
            return Native.KaonNode_IsValid(Handle) != 0;
        }
    }

    internal void CheckAlive() => ObjectDisposedException.ThrowIf(!IsValid, this);

    public Node? Parent
    {
        get
        {
            CheckAlive();
            return OwnerDocument.Resolve(Native.KaonNode_GetParent(Handle));
        }
    }

    public unsafe string TextContent
    {
        get
        {
            CheckAlive();
            return Utf8.Read(Handle, StringProperty.Text)
                ?? throw new InvalidOperationException("Could not read node text.");
        }
        set
        {
            OwnerDocument.Application.CheckThread();
            Span<byte> bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]);
            fixed (byte* text = bytes)
                Native.KaonNode_SetTextN(Handle, text, (nuint)(bytes.Length - 1)).Check();
        }
    }

    public void AppendChild(Node child)
    {
        ArgumentNullException.ThrowIfNull(child);
        OwnerDocument.Application.CheckThread();
        if (child.OwnerDocument != OwnerDocument)
            throw new ArgumentException("The child belongs to another document.", nameof(child));
        Native.KaonNode_AppendChild(Handle, child.Handle).Check();
    }

    /// <summary>Detaches this subtree. Its nodes and listeners remain valid.</summary>
    public void Remove()
    {
        OwnerDocument.Application.CheckThread();
        Native.KaonNode_Remove(Handle).Check();
    }

    /// <summary>Destroys this node, its descendants and their event registrations.</summary>
    public void Destroy()
    {
        OwnerDocument.Application.CheckThread();
        Native.KaonNode_Destroy(Handle).Check();
    }
}

public sealed class Text : Node
{
    internal Text(Document document, NodeHandle handle) : base(document, handle, NodeType.Text) { }
}

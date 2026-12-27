using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonNode_GetChildNodeCount(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetChildNode(NodeHandle node, nuint index);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_GetChildElementCount(NodeHandle element);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonElement_GetChild(NodeHandle element, nuint index);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetFirstChild(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetLastChild(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonElement_GetFirstElementChild(NodeHandle element);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonElement_GetLastElementChild(NodeHandle element);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetNextSibling(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetPreviousSibling(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetNextElementSibling(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetPreviousElementSibling(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonNode_IsConnected(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonNode_Contains(NodeHandle node, NodeHandle other);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_CloneNode(NodeHandle node, int deep);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_InsertBefore(NodeHandle parent, NodeHandle child, NodeHandle reference);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_ReplaceChild(NodeHandle parent, NodeHandle child, NodeHandle oldChild);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_RemoveChild(NodeHandle parent, NodeHandle child);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_ReplaceChildren(NodeHandle parent, NodeHandle* children, nuint count);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_GetInnerHtml(NodeHandle element, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_GetOuterHtml(NodeHandle element, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonElement_SetInnerHtml(NodeHandle element, byte* html);
}

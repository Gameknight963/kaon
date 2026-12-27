using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_GetStyleProperty(NodeHandle element, byte* name, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_GetComputedStyle(NodeHandle element, byte* name, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonElement_SetStyleProperty(NodeHandle element, byte* name, byte* value, int important);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonElement_RemoveStyleProperty(NodeHandle element, byte* name);
}

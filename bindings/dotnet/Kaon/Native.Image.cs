using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct ImageHandle(ulong Id);

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ImageHandle KaonImage_FromBytes(byte* data, nuint length);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ImageHandle KaonImage_FromRgba(byte* data, nuint length, uint width, uint height);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonImage_Release(ImageHandle image);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint KaonImage_GetWidth(ImageHandle image);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial uint KaonImage_GetHeight(ImageHandle image);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonImage_CopyRgba(ImageHandle image, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ImageHandle KaonWindow_GetIcon(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_SetIcon(WindowHandle window, ImageHandle image);
}

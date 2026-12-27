using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

internal struct KaonResourceResponse { }

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_SetResourceDirectory(ApplicationHandle app, byte* path);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_SetResourceProvider(ApplicationHandle app, delegate* unmanaged[Cdecl]<byte*, KaonResourceResponse*, void*, void> provider, void* user);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonResourceResponse_SetBytes(KaonResourceResponse* response, byte* bytes, nuint length);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_SetLinkHandler(WindowHandle window, delegate* unmanaged[Cdecl]<WindowHandle, byte*, void*, int> callback, void* user);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_LoadHtml(WindowHandle window, byte* html, byte* baseUrl);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_LoadFile(WindowHandle window, byte* path);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_Navigate(WindowHandle window, byte* url);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonWindow_GetUrl(WindowHandle window, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonWindow_CanGoBack(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonWindow_CanGoForward(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_GoBack(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_GoForward(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_Reload(WindowHandle window);
}

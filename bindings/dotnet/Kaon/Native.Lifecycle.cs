using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

internal enum LifecycleEvent { Quitting, Closing, Closed, Exited, Hidden, DocumentLoaded }

internal static unsafe partial class Native
{
    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_SetLifecycleHandler(ApplicationHandle app, delegate* unmanaged[Cdecl]<LifecycleEvent, WindowHandle, void*, int> callback, void* user);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_RunWithMainWindow(ApplicationHandle app, WindowHandle mainWindow);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_ForceQuit(ApplicationHandle app);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_Show(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_Hide(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_Close(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_ShowDialog(WindowHandle window, WindowHandle owner);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonWindow_IsVisible(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial WindowHandle KaonWindow_GetOwner(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_SetOwner(WindowHandle window, WindowHandle owner);
}

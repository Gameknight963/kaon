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
}

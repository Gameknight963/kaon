using System.Runtime.InteropServices;

namespace Kaon;

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct ApplicationHandle(ulong Id);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct WindowHandle(ulong Id);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct DocumentHandle(ulong Id);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct NodeHandle(DocumentHandle Document, ulong Id);

[StructLayout(LayoutKind.Sequential)]
internal readonly record struct ListenerHandle(ulong Id);

// Opaque. Only the address supplied to the callback is meaningful.
internal struct KaonEvent { }

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct EventInit
{
    public int Bubbles;
    public int Cancelable;
    public void* Data;
}

internal enum Result
{
    Ok,
    InvalidHandle,
    InvalidArgument,
    InvalidState,
    Error,
    InvalidNodeType,
    DefaultPrevented
}

internal static class Results
{
    internal static void Check(this Result result, [System.Runtime.CompilerServices.CallerMemberName] string? operation = null)
    {
        if (result == Result.Ok)
            return;

        throw result switch
        {
            Result.InvalidHandle => new ObjectDisposedException(operation, "The native handle is no longer valid."),
            Result.InvalidArgument => new ArgumentException($"Invalid argument for {operation}."),
            Result.InvalidState => new InvalidOperationException($"{operation} is unavailable in the current application state."),
            Result.InvalidNodeType => new InvalidOperationException($"{operation} is unavailable for this node type."),
            _ => new InvalidOperationException($"Kaon failed in {operation} ({result}).")
        };
    }
}

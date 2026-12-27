using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

internal sealed class KaonSynchronizationContext(Application application) : SynchronizationContext
{
    public override SynchronizationContext CreateCopy() => this;

    public override void Post(SendOrPostCallback d, object? state)
    {
        Result result = Enqueue(d, state);
        // Awaited work can finish on a worker after the UI loop has closed.
        // Throwing from Post then would surface on an unrelated pool thread.
        if (result != Result.InvalidState && result != Result.InvalidHandle)
            result.Check();
    }

    public override void Send(SendOrPostCallback d, object? state)
    {
        ArgumentNullException.ThrowIfNull(d);
        if (application.IsApplicationThread)
        {
            application.CheckAlive();
            if (!application.IsRunning)
                throw new InvalidOperationException("The UI loop has stopped.");
            d(state);
            return;
        }

        TaskCompletionSource completion = new(TaskCreationOptions.RunContinuationsAsynchronously);
        Enqueue(d, state, completion).Check();
        completion.Task.GetAwaiter().GetResult();
    }

    internal unsafe Result Enqueue(SendOrPostCallback callback, object? state, TaskCompletionSource? completion = null)
    {
        ArgumentNullException.ThrowIfNull(callback);
        WorkItem item = new(application, callback, state, completion);
        GCHandle<WorkItem> root = new(item);
        Result result = Result.Error;
        try
        {
            void* user = GCHandle<WorkItem>.ToIntPtr(root).ToPointer();
            result = Native.KaonApplication_PostEx(application.Handle, &Invoke, user, &Release);
            return result;
        }
        finally
        {
            if (result != Result.Ok)
                root.Dispose();
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Invoke(void* user)
    {
        WorkItem item = GCHandle<WorkItem>.FromIntPtr(new(user)).Target!;
        try
        {
            item.Callback(item.State);
            item.Completion?.TrySetResult();
        }
        catch (Exception error)
        {
            if (item.Completion != null)
                item.Completion.TrySetException(error);
            else
                item.Application.HandleException(error);
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Release(void* user)
    {
        GCHandle<WorkItem> root = GCHandle<WorkItem>.FromIntPtr(new(user));
        // A synchronous sender must also be released if shutdown skipped Invoke.
        root.Target!.Completion?.TrySetCanceled();
        root.Dispose();
    }

    private sealed record WorkItem(Application Application, SendOrPostCallback Callback,
        object? State, TaskCompletionSource? Completion);
}

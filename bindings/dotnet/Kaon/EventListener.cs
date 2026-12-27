using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

public sealed class EventListener : IDisposable
{
    private readonly ListenerHandle _handle;
    private Node? _owner;
    private Action<Event>? _handler;
    internal Delegate? Subscription { get; private set; }
    public string Type { get; }
    public bool IsDisposed => _owner == null;

    internal unsafe EventListener(Node owner, string type, Action<Event> handler, bool capture, Delegate? subscription = null)
    {
        ArgumentException.ThrowIfNullOrEmpty(type);
        ArgumentNullException.ThrowIfNull(handler);
        owner.CheckAlive();
        _owner = owner;
        Type = type;
        _handler = handler;
        Subscription = subscription;

        // The managed tree owns subscriptions. A native strong handle would
        // keep a detached subtree alive through its own event handlers.
        GCHandle root = GCHandle.Alloc(this, GCHandleType.Weak);
        try
        {
            owner.Remember(this);
            void* user = GCHandle.ToIntPtr(root).ToPointer();
            fixed (byte* name = Utf8.Encode(type, stackalloc byte[Utf8.BufferSize]))
                _handle = capture
                    ? Native.KaonNode_AddCaptureEventListenerEx(owner.Handle, name, &Receive, user, &Release)
                    : Native.KaonNode_AddEventListenerEx(owner.Handle, name, &Receive, user, &Release);
            if (_handle.Id == 0)
                throw new InvalidOperationException($"Could not register listener for {type}.");
        }
        catch
        {
            owner.Forget(this);
            root.Free();
            throw;
        }
    }

    public void Dispose()
    {
        if (_owner == null)
            return;

        _owner.OwnerDocument.Application.CheckThread();
        // A handler can destroy its own node. Its registration is already
        // gone in that case, but native cleanup waits for the handler to return.
        Result result = Native.KaonNode_RemoveEventListener(_owner.Handle, _handle);
        if (result != Result.InvalidHandle)
            result.Check();
        Detach();
    }

    private void Detach()
    {
        _owner?.Forget(this);
        Subscription = null;
        _handler = null;
        _owner = null;
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Release(void* user)
    {
        GCHandle root = GCHandle.FromIntPtr(new(user));
        (root.Target as EventListener)?.Detach();
        root.Free();
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Receive(KaonEvent* native, void* user)
    {
        if (GCHandle.FromIntPtr(new(user)).Target is not EventListener listener || listener._owner is not Node owner)
            return;
        try
        {
            Event e = Event.Snapshot(native, owner, listener.Type);
            try
            {
                listener._handler!(e);
            }
            finally
            {
                e.Finish(native);
            }
        }
        catch (Exception error)
        {
            if (!owner.OwnerDocument.Application.HandleException(error))
                Native.KaonEvent_StopImmediatePropagation(native);
        }
    }
}

public partial class Node
{
    private List<EventListener>? _subscriptions;

    /// <summary>Registers a listener while this subtree is reachable or until explicitly disposed.</summary>
    public EventListener AddEventListener(string type, Action<Event> handler, bool capture = false) =>
        new(this, type, handler, capture);

    /// <summary>Dispatches synchronously. Returns false if a listener canceled the event.</summary>
    public bool DispatchEvent(string type, object? data = null, bool bubbles = false, bool cancelable = false)
    {
        try
        {
            return OwnerDocument.Application.Dispatch(this, type, data, bubbles, cancelable);
        }
        finally
        {
            GC.KeepAlive(this);
        }
    }

    private void Subscribe<T>(string type, Action<T>? handler) where T : Event
    {
        if (handler == null)
            return;

        _ = new EventListener(this, type, (Event e) => handler((T)e), false, handler);
    }

    private void Unsubscribe<T>(string type, Action<T>? handler) where T : Event
    {
        OwnerDocument.Application.CheckThread();
        if (handler == null || _subscriptions == null)
            return;

        // C# -= removes the last matching subscription.
        for (int i = _subscriptions.Count - 1; i >= 0; --i)
        {
            EventListener listener = _subscriptions[i];
            if (listener.Type == type && Equals(listener.Subscription, handler))
            {
                listener.Dispose();
                return;
            }
        }
    }

    internal void Remember(EventListener listener) => (_subscriptions ??= new()).Add(listener);
    internal void Forget(EventListener listener) => _subscriptions?.Remove(listener);
}

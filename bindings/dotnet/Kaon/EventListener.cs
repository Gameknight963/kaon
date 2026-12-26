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

        // Ownership passes to native code only on successful registration.
        GCHandle<EventListener> root = new(this);
        try
        {
            void* user = GCHandle<EventListener>.ToIntPtr(root).ToPointer();
            fixed (byte* name = Utf8.Encode(type, stackalloc byte[Utf8.BufferSize]))
                _handle = capture
                    ? Native.KaonNode_AddCaptureEventListenerEx(owner.Handle, name, &Receive, user, &Release)
                    : Native.KaonNode_AddEventListenerEx(owner.Handle, name, &Receive, user, &Release);
            if (_handle.Id == 0)
                throw new InvalidOperationException($"Could not register listener for {type}.");
        }
        catch
        {
            root.Dispose();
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
        if (Subscription != null)
            _owner?.Forget(this);
        Subscription = null;
        _handler = null;
        _owner = null;
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Release(void* user)
    {
        GCHandle<EventListener> root = GCHandle<EventListener>.FromIntPtr(new(user));
        root.Target!.Detach();
        root.Dispose();
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void Receive(KaonEvent* native, void* user)
    {
        EventListener listener = GCHandle<EventListener>.FromIntPtr(new(user)).Target!;
        Node owner = listener._owner!;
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

    /// <summary>Registers a listener until disposed or the native node is destroyed.</summary>
    public EventListener AddEventListener(string type, Action<Event> handler, bool capture = false) =>
        new(this, type, handler, capture);

    /// <summary>Dispatches synchronously. Returns false if a listener canceled the event.</summary>
    public bool DispatchEvent(string type, object? data = null, bool bubbles = false, bool cancelable = false) =>
        OwnerDocument.Application.Dispatch(this, type, data, bubbles, cancelable);

    private void Subscribe<T>(string type, Action<T>? handler) where T : Event
    {
        if (handler == null)
            return;

        EventListener listener = new(this, type, (Event e) => handler((T)e), false, handler);
        (_subscriptions ??= new()).Add(listener);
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

    internal void Forget(EventListener listener) => _subscriptions?.Remove(listener);
}

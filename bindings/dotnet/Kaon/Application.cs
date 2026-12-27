using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace Kaon;

/// <summary>Owns the windows and the native UI loop on the creating thread.</summary>
public sealed partial class Application : IDisposable
{
    private readonly int _threadId = Environment.CurrentManagedThreadId;
    private readonly KaonSynchronizationContext _context;
    private ExceptionDispatchInfo? _runFailure;
    private DispatchFrame? _dispatch;
    private bool _reportingException;

    internal ApplicationHandle Handle { get; }
    internal bool IsApplicationThread => Environment.CurrentManagedThreadId == _threadId;
    public bool IsDisposed { get; private set; }
    public bool IsRunning { get; private set; }

    /// <summary>Reports failures in event handlers, posted actions and async
    /// callbacks that resume on Kaon's synchronization context. Set Handled
    /// to continue. Otherwise DispatchEvent or Run rethrows the exception
    /// after native code returns.</summary>
    public event Action<UnhandledExceptionEventArgs>? UnhandledException;

    public unsafe Application()
    {
        _context = new(this);
        Handle = Native.KaonApplication_Create();
        if (Handle.Id == 0)
            throw new InvalidOperationException("Kaon supports one active application per UI thread and one Run per process.");
        Native.KaonApplication_SetLifecycleHandler(Handle, &OnLifecycle, null).Check();
        _current = this;
        Resources = new(this);
        Native.KaonApplication_SetResourceProvider(Handle, &ResolveResource, null).Check();
    }

    internal void CheckThread()
    {
        if (!IsApplicationThread)
            throw new InvalidOperationException("Kaon must be used on its application thread.");
    }

    internal void CheckAlive()
    {
        CheckThread();
        ObjectDisposedException.ThrowIf(IsDisposed, this);
    }

    /// <summary>Runs until Quit or ForceQuit, even when no windows remain. By default,
    /// await in a UI callback resumes on this thread while the loop is running.
    /// On Windows, mark the entry point with <c>[STAThread]</c> for OLE support.</summary>
    public void Run() => RunCore(null);

    /// <summary>Shows the main window and requests application shutdown when it closes.</summary>
    public void Run(Window mainWindow)
    {
        ArgumentNullException.ThrowIfNull(mainWindow);
        if (mainWindow.Application != this)
            throw new ArgumentException("Window belongs to another application.", nameof(mainWindow));
        RunCore(mainWindow);
    }

    private void RunCore(Window? mainWindow)
    {
        CheckAlive();
        if (IsRunning || _dispatch != null)
            throw new InvalidOperationException("Cannot start the event loop during dispatch.");
        if (OperatingSystem.IsWindows() && Thread.CurrentThread.GetApartmentState() != ApartmentState.STA)
            throw new InvalidOperationException("Kaon requires an STA thread on Windows. Add [STAThread] to Main.");

        SynchronizationContext? previous = SynchronizationContext.Current;
        SynchronizationContext.SetSynchronizationContext(_context);
        IsRunning = true;
        Result result;
        try
        {
            result = mainWindow == null
                ? Native.KaonApplication_Run(Handle)
                : Native.KaonApplication_RunWithMainWindow(Handle, mainWindow.Handle);
        }
        finally
        {
            IsRunning = false;
            SynchronizationContext.SetSynchronizationContext(previous);
        }

        ExceptionDispatchInfo? failure = _runFailure;
        _runFailure = null;
        failure?.Throw();
        result.Check();
    }

    /// <summary>Queues an action on the UI thread from any thread. Actions
    /// posted before Run wait for startup. Shutdown discards pending actions
    /// and rejects new ones.</summary>
    public void Post(Action action)
    {
        ArgumentNullException.ThrowIfNull(action);
        _context.Enqueue(static (object? state) => ((Action)state!)(), action).Check();
    }

    /// <summary>Requests that all windows close after the current callback returns.
    /// May be called repeatedly while the event loop is running.</summary>
    public void Quit()
    {
        CheckAlive();
        CompleteLifecycle(Native.KaonApplication_Quit(Handle));
    }

    public void ForceQuit()
    {
        CheckAlive();
        Native.KaonApplication_ForceQuit(Handle).Check();
    }

    public void Dispose()
    {
        if (IsDisposed)
            return;
        CheckThread();
        Native.KaonApplication_Destroy(Handle).Check();
        IsDisposed = true;
        _current = null;
        foreach (Window window in _windows)
        {
            window.Document.ReleaseTree();
            window.EndDialog();
        }
        _windows.Clear();
    }

    // Each nested dispatch has its own exception boundary and borrowed data.
    private sealed class DispatchFrame : IDisposable
    {
        private readonly Application _application;
        private readonly DispatchFrame? _previous;
        public GCHandle Payload;
        public ExceptionDispatchInfo? Failure;

        public DispatchFrame(Application application)
        {
            _application = application;
            _previous = application._dispatch;
            application._dispatch = this;
        }

        public bool Complete(Result result)
        {
            Failure?.Throw();
            if (result == Result.DefaultPrevented)
                return false;
            result.Check();
            return true;
        }

        public void Dispose()
        {
            _application._dispatch = _previous;
            if (Payload.IsAllocated)
                Payload.Free();
        }
    }

    internal unsafe bool Dispatch(Node target, string type, object? data, bool bubbles, bool cancelable)
    {
        CheckAlive();
        ArgumentException.ThrowIfNullOrEmpty(type);
        using DispatchFrame frame = new(this);
        EventInit init = new() { Bubbles = bubbles ? 1 : 0, Cancelable = cancelable ? 1 : 0 };
        if (data != null)
        {
            frame.Payload = GCHandle.Alloc(data);
            init.Data = GCHandle.ToIntPtr(frame.Payload).ToPointer();
        }

        fixed (byte* name = Utf8.Encode(type, stackalloc byte[Utf8.BufferSize]))
            return frame.Complete(Native.KaonNode_DispatchEvent(target.Handle, name, &init));
    }

    internal unsafe bool DispatchForm(FormElement form, delegate*<NodeHandle, Result> action)
    {
        CheckAlive();
        using DispatchFrame frame = new(this);
        return frame.Complete(action(form.Handle));
    }

    internal unsafe object? GetPayload(KaonEvent* e)
    {
        // A native caller can supply arbitrary data. Only unwrap our own handle.
        if (_dispatch is { Payload.IsAllocated: true } frame &&
            Native.KaonEvent_GetData(e) == GCHandle.ToIntPtr(frame.Payload).ToPointer())
            return frame.Payload.Target;
        return null;
    }

    // Never unwind a managed exception through Rust. A handled failure allows
    // dispatch to continue. Otherwise the nearest managed entry point rethrows.
    internal bool HandleException(Exception exception)
    {
        if (!_reportingException && UnhandledException is Action<UnhandledExceptionEventArgs> observer)
        {
            UnhandledExceptionEventArgs args = new(exception);
            try
            {
                _reportingException = true;
                observer(args);
                if (args.Handled)
                    return true;
            }
            catch (Exception observerError)
            {
                exception = new AggregateException(exception, observerError);
            }
            finally
            {
                _reportingException = false;
            }
        }

        if (_dispatch != null)
            _dispatch.Failure ??= ExceptionDispatchInfo.Capture(exception);
        else
        {
            _runFailure ??= ExceptionDispatchInfo.Capture(exception);
            Native.KaonApplication_ForceQuit(Handle);
        }
        return false;
    }
}

public sealed class UnhandledExceptionEventArgs : EventArgs
{
    internal UnhandledExceptionEventArgs(Exception exception) => Exception = exception;
    public Exception Exception { get; }
    public bool Handled { get; set; }
}

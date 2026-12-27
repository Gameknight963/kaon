using System.ComponentModel;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Runtime.ExceptionServices;

namespace Kaon;

public sealed class WindowEventArgs(Window window) : EventArgs
{
    public Window Window { get; } = window;
}

public sealed partial class Application
{
    [ThreadStatic]
    private static Application? _current;
    private readonly List<Window> _windows = [];
    private ExceptionDispatchInfo? _lifecycleFailure;

    public IReadOnlyList<Window> Windows => _windows.AsReadOnly();
    public event Action<CancelEventArgs>? Quitting;
    public event Action<WindowEventArgs>? WindowClosed;
    public event Action? Exited;

    internal unsafe void Register(Window window)
    {
        Native.KaonWindow_SetLinkHandler(window.Handle, &ActivateLink, null).Check();
        _windows.Add(window);
    }

    internal void CompleteLifecycle(Result result)
    {
        ExceptionDispatchInfo? failure = _lifecycleFailure;
        _lifecycleFailure = null;
        failure?.Throw();
        if (result != Result.DefaultPrevented)
            result.Check();
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int OnLifecycle(LifecycleEvent kind, WindowHandle handle, void* user)
    {
        Application app = _current!;
        try
        {
            switch (kind)
            {
                case LifecycleEvent.Quitting:
                    CancelEventArgs args = new();
                    app.Quitting?.Invoke(args);
                    return args.Cancel ? 1 : 0;
                case LifecycleEvent.Exited:
                    app.Exited?.Invoke();
                    break;
                default:
                    Window window = app._windows.First((Window item) => item.Handle == handle);
                    if (kind == LifecycleEvent.Closing)
                        return window.RaiseClosing() ? 1 : 0;
                    if (kind == LifecycleEvent.DocumentLoaded)
                    {
                        window.RaiseDocumentLoaded();
                        return 0;
                    }
                    window.EndDialog();
                    if (kind == LifecycleEvent.Closed)
                    {
                        app._windows.Remove(window);
                        window.Document.ReleaseTree();
                        window.RaiseClosed();
                        app.WindowClosed?.Invoke(new(window));
                    }
                    break;
            }
            return 0;
        }
        catch (Exception exception)
        {
            if (app.IsRunning)
                app.HandleException(exception);
            else
                app._lifecycleFailure ??= ExceptionDispatchInfo.Capture(exception);
            return 1;
        }
    }
}

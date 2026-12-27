using System.ComponentModel;

namespace Kaon;

public sealed partial class Window
{
    public event Action<CancelEventArgs>? Closing;
    public event Action? Closed;

    private void CheckAlive() => ObjectDisposedException.ThrowIf(IsClosed, this);

    public bool IsVisible
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_IsVisible(_handle) != 0;
        }
    }

    public void Show()
    {
        CheckAlive();
        Native.KaonWindow_Show(_handle).Check();
    }

    public void Hide()
    {
        CheckAlive();
        Application.CompleteLifecycle(Native.KaonWindow_Hide(_handle));
    }

    public void Close()
    {
        CheckAlive();
        Application.CompleteLifecycle(Native.KaonWindow_Close(_handle));
    }

    internal bool RaiseClosing()
    {
        CancelEventArgs args = new();
        Closing?.Invoke(args);
        return args.Cancel;
    }

    internal void RaiseClosed() => Closed?.Invoke();
}

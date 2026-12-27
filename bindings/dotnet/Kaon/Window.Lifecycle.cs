using System.ComponentModel;

namespace Kaon;

public sealed partial class Window
{
    private TaskCompletionSource? _dialog;

    public event Action<CancelEventArgs>? Closing;
    public event Action? Closed;

    private void CheckAlive() => ObjectDisposedException.ThrowIf(IsClosed, this);

    public Window? Owner
    {
        get
        {
            CheckAlive();
            WindowHandle owner = Native.KaonWindow_GetOwner(_handle);
            return Application.Windows.FirstOrDefault((Window item) => item.Handle == owner);
        }
        set
        {
            CheckAlive();
            value?.CheckAlive();
            Native.KaonWindow_SetOwner(_handle, value?.Handle ?? default).Check();
        }
    }

    public IReadOnlyList<Window> OwnedWindows
    {
        get
        {
            CheckAlive();
            return Application.Windows.Where((Window item) => item.Owner == this).ToArray();
        }
    }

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

    /// <summary>Disables input to the owner until this window is hidden or closed.</summary>
    public Task ShowDialogAsync(Window owner)
    {
        ArgumentNullException.ThrowIfNull(owner);
        CheckAlive();
        owner.CheckAlive();
        Native.KaonWindow_ShowDialog(_handle, owner.Handle).Check();
        _dialog = new(TaskCreationOptions.RunContinuationsAsynchronously);
        return _dialog.Task;
    }

    internal void EndDialog()
    {
        _dialog?.TrySetResult();
        _dialog = null;
    }

    internal bool RaiseClosing()
    {
        CancelEventArgs args = new();
        Closing?.Invoke(args);
        return args.Cancel;
    }

    internal void RaiseClosed() => Closed?.Invoke();
}

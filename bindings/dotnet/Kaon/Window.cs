namespace Kaon;

/// <summary>Create windows before Application.Run. Dispose can discard a
/// window before startup. Closing a running window releases its document.</summary>
public sealed class Window : IDisposable
{
    private readonly WindowHandle _handle;

    public Application Application { get; }
    public Document Document { get; }

    public unsafe Window(Application application, string title, string html = "<!doctype html>")
    {
        ArgumentNullException.ThrowIfNull(application);
        Application = application;
        application.CheckAlive();

        fixed (byte* titleBytes = Utf8.Encode(title, stackalloc byte[Utf8.BufferSize]))
        fixed (byte* htmlBytes = Utf8.Encode(html, stackalloc byte[Utf8.BufferSize]))
            _handle = Native.KaonWindow_Create(application.Handle, titleBytes, htmlBytes);

        if (_handle.Id == 0)
            throw new InvalidOperationException("Could not create a window. Create windows before calling Run.");
        Document = new(this, Native.KaonWindow_GetDocument(_handle));
    }

    public bool IsClosed
    {
        get
        {
            Application.CheckThread();
            return Application.IsDisposed || Native.KaonWindow_GetDocument(_handle).Id == 0;
        }
    }

    public void Dispose()
    {
        if (!IsClosed)
            Native.KaonWindow_Destroy(_handle).Check();
    }
}

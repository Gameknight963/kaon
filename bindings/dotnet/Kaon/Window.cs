namespace Kaon;

/// <summary>An application-owned window. Show requests presentation on the UI loop.</summary>
public sealed partial class Window : IDisposable
{
    private readonly WindowHandle _handle;
    internal WindowHandle Handle => _handle;

    public Application Application { get; }
    public Document Document { get; private set; }

    public unsafe Window(Application application, string title, string html = "<!doctype html>")
    {
        ArgumentNullException.ThrowIfNull(application);
        Application = application;
        application.CheckAlive();

        fixed (byte* titleBytes = Utf8.Encode(title, stackalloc byte[Utf8.BufferSize]))
        fixed (byte* htmlBytes = Utf8.Encode(html, stackalloc byte[Utf8.BufferSize]))
            _handle = Native.KaonWindow_Create(application.Handle, titleBytes, htmlBytes);

        if (_handle.Id == 0)
            throw new InvalidOperationException("Could not create a window. The application may be shutting down.");
        Document = new(this, Native.KaonWindow_GetDocument(_handle));
        application.Register(this);
        try
        {
            // Parsing the initial HTML may invoke a managed resource provider.
            application.CompleteLifecycle(Result.Ok);
        }
        catch
        {
            Dispose();
            throw;
        }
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
            Application.CompleteLifecycle(Native.KaonWindow_Destroy(_handle));
    }
}

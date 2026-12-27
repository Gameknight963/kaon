using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace Kaon;

public sealed class LinkActivatedEventArgs(Uri uri) : EventArgs
{
    public Uri Uri { get; } = uri;
    public bool Handled { get; set; }
}

/// <summary>Resolves paths under app:/// from application code, embedded
/// resources and then the optional directory, in that order.</summary>
public sealed class ApplicationResources
{
    private readonly Application _application;
    private readonly Dictionary<string, (Assembly Assembly, string Name)> _entries = new(StringComparer.Ordinal);
    private string? _directory;

    internal ApplicationResources(Application application) => _application = application;

    /// <summary>Receives decoded paths without a leading slash. Return null to
    /// fall through. The callback must not call Kaon while a page is loading.</summary>
    public Func<string, byte[]?>? Provider { get; set; }

    public unsafe string? Directory
    {
        get => _directory;
        set
        {
            _application.CheckAlive();
            string? absolute = value == null ? null : Path.GetFullPath(value);
            if (absolute == null)
                Native.KaonApplication_SetResourceDirectory(_application.Handle, null).Check();
            else
            {
                fixed (byte* path = Utf8.Encode(absolute, stackalloc byte[Utf8.BufferSize]))
                    Native.KaonApplication_SetResourceDirectory(_application.Handle, path).Check();
            }
            _directory = absolute;
        }
    }

    /// <summary>Mounts manifest names under a slash-separated prefix. Use
    /// EmbeddedResource with LogicalName="%(Identity)" to preserve paths.</summary>
    public void AddAssembly(Assembly assembly, string prefix = "")
    {
        ArgumentNullException.ThrowIfNull(assembly);
        ArgumentNullException.ThrowIfNull(prefix);
        _application.CheckAlive();
        prefix = prefix.Replace('\\', '/').Trim('/');
        if (prefix.Length > 0)
            prefix += "/";
        foreach (string name in assembly.GetManifestResourceNames())
        {
            string key = name.Replace('\\', '/');
            if (key.StartsWith(prefix, StringComparison.Ordinal))
                _entries[key[prefix.Length..]] = (assembly, name);
        }
    }

    internal byte[]? Resolve(string path)
    {
        byte[]? bytes = Provider?.Invoke(path);
        if (bytes != null || !_entries.TryGetValue(path, out (Assembly Assembly, string Name) entry))
            return bytes;
        using Stream? stream = entry.Assembly.GetManifestResourceStream(entry.Name);
        if (stream == null)
            return null;
        byte[] data = new byte[checked((int)stream.Length)];
        stream.ReadExactly(data);
        return data;
    }
}

public sealed partial class Application
{
    public ApplicationResources Resources { get; }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe void ResolveResource(byte* name, KaonResourceResponse* response, void* user)
    {
        Application app = _current!;
        try
        {
            byte[]? data = app.Resources.Resolve(Utf8.Decode(name)!);
            if (data != null)
            {
                fixed (byte* bytes = data)
                    Native.KaonResourceResponse_SetBytes(response, bytes, (nuint)data.Length).Check();
            }
        }
        catch (Exception error)
        {
            app._lifecycleFailure ??= ExceptionDispatchInfo.Capture(error);
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(CallConvCdecl)])]
    private static unsafe int ActivateLink(WindowHandle handle, byte* url, void* user)
    {
        Application app = _current!;
        try
        {
            Window window = app._windows.First((Window item) => item.Handle == handle);
            return window.RaiseLink(new Uri(Utf8.Decode(url)!, UriKind.Absolute)) ? 1 : 0;
        }
        catch (Exception error)
        {
            app.HandleException(error);
            return 1;
        }
    }
}

public sealed partial class Window
{
    public event Action? DocumentLoaded;
    public event Action<LinkActivatedEventArgs>? LinkActivated;

    internal void RaiseDocumentLoaded()
    {
        Document.ReleaseTree();
        Document = new(this, Native.KaonWindow_GetDocument(Handle));
        DocumentLoaded?.Invoke();
    }

    internal bool RaiseLink(Uri url)
    {
        LinkActivatedEventArgs args = new(url);
        LinkActivated?.Invoke(args);
        return args.Handled;
    }

    public unsafe Uri Url
    {
        get
        {
            CheckAlive();
            nuint length = Native.KaonWindow_GetUrl(Handle, null, 0);
            byte[] buffer = new byte[checked((int)length + 1)];
            fixed (byte* bytes = buffer)
            {
                Native.KaonWindow_GetUrl(Handle, bytes, (nuint)buffer.Length);
                return new(Utf8.Decode(bytes)!, UriKind.Absolute);
            }
        }
    }

    /// <summary>Loads trusted HTML. Relative links use baseUrl or app:///.</summary>
    public unsafe void LoadHtml(string html, string? baseUrl = null)
    {
        CheckAlive();
        fixed (byte* text = Utf8.Encode(html, stackalloc byte[Utf8.BufferSize]))
        fixed (byte* url = Utf8.Encode(baseUrl ?? "app:///", stackalloc byte[Utf8.BufferSize]))
            Application.CompleteLifecycle(Native.KaonWindow_LoadHtml(Handle, text, url));
    }

    /// <summary>Resolves relative paths against the current working directory.</summary>
    public unsafe void LoadFile(string path)
    {
        ArgumentException.ThrowIfNullOrEmpty(path);
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(path, stackalloc byte[Utf8.BufferSize]))
            Application.CompleteLifecycle(Native.KaonWindow_LoadFile(Handle, bytes));
    }

    /// <summary>Loads an application resource or local file, resolving relative URLs against this page.</summary>
    public unsafe void Navigate(string url)
    {
        ArgumentNullException.ThrowIfNull(url);
        CheckAlive();
        fixed (byte* bytes = Utf8.Encode(url, stackalloc byte[Utf8.BufferSize]))
            Application.CompleteLifecycle(Native.KaonWindow_Navigate(Handle, bytes));
    }

    public bool CanGoBack
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_CanGoBack(Handle) != 0;
        }
    }

    public bool CanGoForward
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_CanGoForward(Handle) != 0;
        }
    }

    public void GoBack()
    {
        CheckAlive();
        Application.CompleteLifecycle(Native.KaonWindow_GoBack(Handle));
    }

    public void GoForward()
    {
        CheckAlive();
        Application.CompleteLifecycle(Native.KaonWindow_GoForward(Handle));
    }

    public void Reload()
    {
        CheckAlive();
        Application.CompleteLifecycle(Native.KaonWindow_Reload(Handle));
    }
}

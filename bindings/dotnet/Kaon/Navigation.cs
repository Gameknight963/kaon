using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace Kaon;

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
}

using System.Drawing;

namespace Kaon;

/// <summary>Immutable RGBA image with independently owned native storage.</summary>
public sealed class Image : IDisposable
{
    private ulong _id;

    internal Image(ImageHandle image)
    {
        if (image.Id == 0)
            throw new InvalidDataException("Could not decode the image. Expected PNG, BMP or ICO data.");
        _id = image.Id;
        Width = checked((int)Native.KaonImage_GetWidth(image));
        Height = checked((int)Native.KaonImage_GetHeight(image));
    }

    public int Width { get; }
    public int Height { get; }
    public Size Size => new(Width, Height);
    public bool IsDisposed => Volatile.Read(ref _id) == 0;

    internal ImageHandle Handle
    {
        get
        {
            ulong id = Volatile.Read(ref _id);
            ObjectDisposedException.ThrowIf(id == 0, this);
            return new(id);
        }
    }

    public static Image FromFile(string path) => FromBytes(File.ReadAllBytes(path));

    public static unsafe Image FromBytes(ReadOnlySpan<byte> data)
    {
        fixed (byte* bytes = data)
            return new(Native.KaonImage_FromBytes(bytes, (nuint)data.Length));
    }

    public static unsafe Image FromRgba(ReadOnlySpan<byte> data, int width, int height)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(width);
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(height);
        if ((long)width * height != data.Length / 4 || data.Length % 4 != 0)
            throw new ArgumentException("Expected four bytes per pixel.", nameof(data));
        fixed (byte* bytes = data)
            return new(Native.KaonImage_FromRgba(bytes, (nuint)data.Length, (uint)width, (uint)height));
    }

    public unsafe void CopyRgba(Span<byte> destination)
    {
        int length = checked(Width * Height * 4);
        if (destination.Length < length)
            throw new ArgumentException("Destination is too small.", nameof(destination));
        fixed (byte* buffer = destination)
        {
            nuint count = Native.KaonImage_CopyRgba(Handle, buffer, (nuint)destination.Length);
            GC.KeepAlive(this);
            ObjectDisposedException.ThrowIf(count == nuint.MaxValue, this);
        }
    }

    public void Dispose()
    {
        Release();
        GC.SuppressFinalize(this);
    }

    private void Release()
    {
        ulong id = Interlocked.Exchange(ref _id, 0);
        if (id != 0)
            Native.KaonImage_Release(new(id));
    }

    ~Image() => Release();
}

public sealed partial class Window
{
    /// <summary>The getter returns a separately disposable image. Assigning
    /// an image retains the pixels until the icon is replaced or the window closes.</summary>
    public Image? Icon
    {
        get
        {
            CheckAlive();
            ImageHandle handle = Native.KaonWindow_GetIcon(Handle);
            return handle.Id == 0 ? null : new(handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetIcon(Handle, value?.Handle ?? default).Check();
            GC.KeepAlive(value);
        }
    }
}

using System.Drawing;

namespace Kaon;

public sealed partial class Window
{
    public unsafe string Title
    {
        get
        {
            CheckAlive();
            nuint length = Native.KaonWindow_GetTitle(_handle, null, 0);
            byte[] buffer = new byte[checked((int)length + 1)];
            fixed (byte* data = buffer)
            {
                Native.KaonWindow_GetTitle(_handle, data, (nuint)buffer.Length);
                return Utf8.Decode(data)!;
            }
        }
        set
        {
            CheckAlive();
            fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
                Native.KaonWindow_SetTitle(_handle, bytes).Check();
        }
    }

    public bool IsFocused
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_IsFocused(_handle) != 0;
        }
    }

    public void Focus()
    {
        CheckAlive();
        Native.KaonWindow_Focus(_handle).Check();
    }

    public SizeF Size
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetSize(_handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetSize(_handle, value).Check();
        }
    }

    public SizeF FrameSize
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetFrameSize(_handle);
        }
    }

    public Size PhysicalSize
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetPhysicalSize(_handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetPhysicalSize(_handle, value).Check();
        }
    }

    public Size PhysicalFrameSize
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetPhysicalFrameSize(_handle);
        }
    }

    public PointF Position
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetPosition(_handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetPosition(_handle, value).Check();
        }
    }

    public Point PhysicalPosition
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetPhysicalPosition(_handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetPhysicalPosition(_handle, value).Check();
        }
    }

    public SizeF MinimumSize
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetMinimumSize(_handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetMinimumSize(_handle, value).Check();
        }
    }

    public SizeF MaximumSize
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetMaximumSize(_handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetMaximumSize(_handle, value).Check();
        }
    }

    public double Opacity
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetOpacity(_handle);
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetOpacity(_handle, value).Check();
        }
    }

    public double ScaleFactor
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetScaleFactor(_handle);
        }
    }

    public bool Resizable
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetResizable(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetResizable(_handle, value ? 1 : 0).Check();
        }
    }

    public bool Decorated
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetDecorated(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetDecorated(_handle, value ? 1 : 0).Check();
        }
    }

    public bool AlwaysOnTop
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetAlwaysOnTop(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetAlwaysOnTop(_handle, value ? 1 : 0).Check();
        }
    }

    public bool Transparent
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetTransparent(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetTransparent(_handle, value ? 1 : 0).Check();
        }
    }

    public bool IgnoreMouseEvents
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetIgnoreMouseEvents(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetIgnoreMouseEvents(_handle, value ? 1 : 0).Check();
        }
    }

    public bool Fullscreen
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetFullscreen(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetFullscreen(_handle, value ? 1 : 0).Check();
        }
    }

    public bool Maximized
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetMaximized(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetMaximized(_handle, value ? 1 : 0).Check();
        }
    }

    public bool Minimized
    {
        get
        {
            CheckAlive();
            return Native.KaonWindow_GetMinimized(_handle) != 0;
        }
        set
        {
            CheckAlive();
            Native.KaonWindow_SetMinimized(_handle, value ? 1 : 0).Check();
        }
    }
}

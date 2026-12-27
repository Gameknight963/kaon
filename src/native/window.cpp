#include <cstdint>

#if defined(_WIN32)
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>

extern "C" void KaonDesktop_OpenBrowser(const wchar_t *url)
{
    ShellExecuteW(nullptr, L"open", url, nullptr, nullptr, SW_SHOWNORMAL);
}

extern "C" void KaonDesktop_SetOwner(void *handle, void *owner)
{
    SetWindowLongPtrW(static_cast<HWND>(handle), GWLP_HWNDPARENT, reinterpret_cast<LONG_PTR>(owner));
}

extern "C" void KaonDesktop_SetEnabled(void *handle, bool enabled)
{
    EnableWindow(static_cast<HWND>(handle), enabled);
}

extern "C" bool KaonDesktop_SetOpacity(void *handle, double opacity)
{
    HWND window = static_cast<HWND>(handle);
    LONG_PTR style = GetWindowLongPtrW(window, GWL_EXSTYLE);
    if (!(style & WS_EX_LAYERED))
        SetWindowLongPtrW(window, GWL_EXSTYLE, style | WS_EX_LAYERED);
    return SetLayeredWindowAttributes(window, 0, static_cast<BYTE>(opacity * 255 + 0.5), LWA_ALPHA) != 0;
}
#elif defined(__APPLE__)
#import <AppKit/AppKit.h>

extern "C" void KaonDesktop_SetOwner(void *handle, void *owner)
{
    NSWindow *window = [(NSView *)handle window];
    NSWindow *parent = [(NSView *)owner window];
    if (window.parentWindow == parent)
        return;
    [window.parentWindow removeChildWindow:window];
    [parent addChildWindow:window ordered:NSWindowAbove];
}

extern "C" bool KaonDesktop_SetOpacity(void *handle, double opacity)
{
    [(NSView *)handle window].alphaValue = opacity;
    return true;
}
#elif defined(__linux__)
#include <dlfcn.h>

// Keep Xlib optional for Wayland-only systems. XChangeProperty expects
// arrays of native longs for format 32, even when long is 64 bits.
extern "C" bool KaonDesktop_SetX11Property(void *display, unsigned long window,
                                          const char *name, unsigned long type,
                                          unsigned long value, bool remove)
{
    using InternAtomFn = unsigned long (*)(void *, const char *, int);
    using ChangePropertyFn = int (*)(void *, unsigned long, unsigned long, unsigned long, int, int, const unsigned char *, int);
    using DeletePropertyFn = int (*)(void *, unsigned long, unsigned long);
    static void *library = dlopen("libX11.so.6", RTLD_LAZY | RTLD_LOCAL);
    if (!library || !display)
        return false;
    static InternAtomFn internAtom = reinterpret_cast<InternAtomFn>(dlsym(library, "XInternAtom"));
    static ChangePropertyFn changeProperty = reinterpret_cast<ChangePropertyFn>(dlsym(library, "XChangeProperty"));
    static DeletePropertyFn deleteProperty = reinterpret_cast<DeletePropertyFn>(dlsym(library, "XDeleteProperty"));
    if (!internAtom || !changeProperty || !deleteProperty)
        return false;
    unsigned long atom = internAtom(display, name, 0);
    if (remove)
        deleteProperty(display, window, atom);
    else
        changeProperty(display, window, atom, type, 32, 0, reinterpret_cast<const unsigned char *>(&value), 1);
    return true;
}
#endif

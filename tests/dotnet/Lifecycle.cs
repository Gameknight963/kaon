using Kaon;
using System.Drawing;
using System.ComponentModel;

internal static partial class Program
{
    private static void UiLifetime(bool explicitQuit)
    {
        using Application app = new();
        using Window main = new(app, "Main");
        int quits = 0;
        int closed = 0;
        bool exited = false;
        app.Quitting += (CancelEventArgs e) => e.Cancel = ++quits == 1;
        app.Exited += () => exited = true;
        app.WindowClosed += (WindowEventArgs e) =>
        {
            Check(e.Window.IsClosed && !app.Windows.Contains(e.Window));
            closed++;
            if (!explicitQuit || e.Window != main)
                return;
            Check(app.Windows.Count == 0);
            app.Post(() =>
            {
                Window replacement = new(app, "Replacement");
                replacement.Show();
                app.Post(() =>
                {
                    app.Quit();
                    Check(quits == 1 && !replacement.IsClosed);
                    app.ForceQuit();
                });
            });
        };
        app.Post(() =>
        {
            Check(main.IsVisible);
            Check(main.ScaleFactor > 0 && main.PhysicalSize.Width > 0);
            Check(main.FrameSize.Width >= main.Size.Width);
            using Image icon = Image.FromRgba(new byte[16 * 16 * 4], 16, 16);
            main.Icon = icon;
            main.Title = "Native window";
            Check(main.Title == "Native window");
            main.Resizable = false;
            Check(!main.Resizable);
            if (!explicitQuit)
            {
                Window second = new(app, "Second");
                second.Show();
                main.Close();
                Check(quits == 1 && !main.IsClosed && !second.IsClosed);
            }
            main.Close();
            Check(!main.IsClosed);
        });
        if (explicitQuit)
        {
            main.Show();
            app.Run();
        }
        else
            app.Run(main);
        Check(exited && closed == 2 && app.Windows.Count == 0);
        Check(quits == (explicitQuit ? 1 : 2));
    }

    private static void Lifecycle(Application app)
    {
        using Window owner = new(app, "Owner");
        using Window child = new(app, "Child");
        IReadOnlyList<Window> windows = app.Windows;
        Check(windows.Count == 2 && !owner.IsVisible);
        byte[] rgba = [15, 42, 33, 255];
        using Image image = Image.FromRgba(rgba, 1, 1);
        owner.Icon = image;
        image.Dispose();
        Throws<ObjectDisposedException>(() => owner.Icon = image);
        using Image copy = owner.Icon!;
        owner.Icon = null;
        Check(copy.Size == new Size(1, 1) && owner.Icon == null);
        byte[] pixels = new byte[4];
        copy.CopyRgba(pixels);
        Check(pixels.SequenceEqual(rgba));
        Throws<InvalidDataException>(() => Image.FromBytes(rgba));
        Throws<ArgumentException>(() => Image.FromRgba(rgba, 2, 1));
        owner.Size = new(500, 300);
        Check(owner.Size == new SizeF(500, 300) && owner.PhysicalSize == new Size(500, 300));
        owner.PhysicalPosition = new(-500, 100);
        Check(owner.Position == new PointF(-500, 100));
        owner.Title = "Application 🪟";
        Check(owner.Title == "Application 🪟");
        owner.MinimumSize = new(200, 100);
        Throws<ArgumentException>(() => owner.MaximumSize = new(100, 50));
        Throws<ArgumentException>(() => owner.Opacity = double.NaN);
        Throws<ArgumentException>(() => owner.Size = new(-100, 50));
        owner.MinimumSize = SizeF.Empty;
        owner.Fullscreen = true;
        owner.Decorated = false;
        owner.Transparent = true;
        owner.IgnoreMouseEvents = true;
        owner.AlwaysOnTop = true;
        owner.Opacity = 0.65;
        Check(owner.Fullscreen && !owner.Decorated && owner.Transparent && owner.IgnoreMouseEvents);
        Check(owner.AlwaysOnTop && owner.Opacity == 0.65);
        child.Owner = owner;
        Check(owner.OwnedWindows.Single() == child && child.Owner == owner);
        Throws<ArgumentException>(() => owner.Owner = child);
        owner.Show();
        Task dialog = child.ShowDialogAsync(owner);
        Check(child.IsVisible && !dialog.IsCompleted);
        Throws<InvalidOperationException>(() => child.Owner = null);
        child.Hide();
        Check(dialog.IsCompletedSuccessfully && !child.IsVisible);
        dialog = child.ShowDialogAsync(owner);
        bool veto = true;
        child.Closing += (CancelEventArgs args) => args.Cancel = veto;
        owner.Close();
        Check(windows.Count == 2 && !dialog.IsCompleted);
        veto = false;
        string order = "";
        child.Closed += () => order += "child";
        owner.Closed += () => order += "owner";
        owner.Close();
        Check(order == "childowner" && windows.Count == 0 && dialog.IsCompletedSuccessfully);
        Throws<ObjectDisposedException>(child.Show);
        Throws<ObjectDisposedException>(() => app.Run(owner));
    }
}

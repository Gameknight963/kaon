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

using Kaon;
using System.Text;

internal static partial class Program
{
    private static void Navigation(Application app)
    {
        using Window window = new(app, "Navigation");
        int loaded = 0;
        window.DocumentLoaded += () =>
        {
            loaded++;
            Check(window.Document.Body.IsValid);
        };
        Check(!window.CanGoBack && !window.CanGoForward);
        Throws<InvalidOperationException>(window.GoBack);
        app.Resources.AddAssembly(typeof(Program).Assembly, "pages");
        window.Navigate("app:///home.html");
        Document home = window.Document;
        Element main = home.GetElementById("home")!;
        Check(loaded == 1 && !window.CanGoBack && main.TextContent == "Home");
        Check(main.GetComputedStyle("display") == "flex");
        Check(main.GetComputedStyle("app-region").Trim() == "drag");
        EventListener listener = main.AddEventListener("test", (Event e) => { });
        window.Navigate("#home");
        Check(window.Url.Fragment == "#home" && home == window.Document && loaded == 1);
        window.GoBack();
        Check(window.Url.Fragment == "" && home == window.Document && window.CanGoForward);
        Throws<InvalidOperationException>(() => window.Navigate("missing.html"));
        Throws<ArgumentException>(() => window.Navigate("https://example.com"));
        Check(window.CanGoForward && window.Document == home && !listener.IsDisposed);
        window.Navigate("next.html");
        Check(!window.CanGoForward && window.CanGoBack && loaded == 2);
        Check(window.Document.GetElementById("next") != null);
        Check(!main.IsValid && listener.IsDisposed);
        Throws<ObjectDisposedException>(() => home.CreateElement("span"));
        window.GoBack();
        Check(window.Document != home && window.Document.GetElementById("home") != null);
        window.GoForward();
        Check(window.Url.AbsolutePath == "/next.html" && loaded == 4);
        window.LoadHtml("<main>inline</main>", "app:///pages/inline.html");
        Document previous = window.Document;
        window.Reload();
        Check(window.Document != previous && window.Document.Body.TextContent == "inline");
        Check(window.Url.AbsolutePath == "/pages/inline.html");
        string directory = Path.Combine(AppContext.BaseDirectory, "pages");
        string path = Path.Combine(directory, "home.html");
        window.LoadFile(Path.GetRelativePath(Environment.CurrentDirectory, path));
        Check(window.Url.IsFile && window.Url.LocalPath == path);
        Check(window.Document.GetElementById("home")!.GetComputedStyle("display") == "flex");
        window.Navigate("next.html");
        Check(window.Url.IsFile && window.Document.GetElementById("next") != null);

        int windowCount = app.Windows.Count;
        app.Resources.Provider = (string key) => throw new IOException(key);
        Throws<IOException>(() => new Window(app, "Failed load", "<link rel=stylesheet href='app:///fail.css'>"));
        Check(app.Windows.Count == windowCount);
        Throws<IOException>(() => window.Navigate("app:///fail.html"));
        app.Resources.Provider = (string key) => key switch
        {
            "test space.html" => Encoding.UTF8.GetBytes("<main>from provider</main>"),
            _ => null
        };
        window.Navigate("app:///test%20space.html");
        Check(window.Document.Body.TextContent == "from provider");
        app.Resources.Provider = null;
        app.Resources.Directory = AppContext.BaseDirectory;
        window.Navigate("app:///pages/home.html");
        Check(window.Document.GetElementById("home")!.GetComputedStyle("display") == "flex");
        app.Resources.Directory = null;
    }

    private static void UiNavigation()
    {
        using Application app = new();
        using Window main = new(app, "Navigation");
        app.Resources.AddAssembly(typeof(Program).Assembly, "pages");
        main.Navigate("app:///home.html");
        using Window dialog = new(app, "Owned dialog") { Transparent = true };
        int loads = 0;
        main.DocumentLoaded += () => loads++;
        app.Post(async () =>
        {
            Task shown = dialog.ShowDialogAsync(main);
            await Task.Delay(60);
            Check(dialog.Transparent);
            dialog.Transparent = false;
            await Task.Delay(60);
            Check(!dialog.Transparent);
            dialog.Hide();
            await shown;
            Check(!dialog.IsVisible);
            main.Navigate("next.html");
            await Task.Delay(80);
            Check(main.Document.GetElementById("next") != null);
            main.GoBack();
            await Task.Delay(80);
            Check(main.Document.GetElementById("home")!.GetComputedStyle("display") == "flex");
            main.Close();
        });
        app.Run(main);
        Check(loads == 2 && dialog.IsClosed);
    }
}

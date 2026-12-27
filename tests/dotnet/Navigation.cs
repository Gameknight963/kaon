using Kaon;

internal static partial class Program
{
    private static void Navigation(Application app)
    {
        int windowCount = app.Windows.Count;
        app.Resources.Provider = (string key) => throw new IOException(key);
        Throws<IOException>(() => new Window(app, "Failed load", "<link rel=stylesheet href='app:///fail.css'>"));
        Check(app.Windows.Count == windowCount);
        app.Resources.Provider = null;
        app.Resources.AddAssembly(typeof(Program).Assembly, "pages");
        using Window embedded = new(app, "Embedded", "<link rel=stylesheet href='theme.css'><main id=home>Home</main>");
        Check(embedded.Document.GetElementById("home")!.GetComputedStyle("display") == "flex");
        app.Resources.Directory = AppContext.BaseDirectory;
        using Window local = new(app, "Local", "<link rel=stylesheet href='pages/theme.css'><main id=home>Home</main>");
        Check(local.Document.GetElementById("home")!.GetComputedStyle("display") == "flex");
        app.Resources.Directory = null;
    }
}

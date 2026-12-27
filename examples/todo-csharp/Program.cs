using Kaon;

internal static class Program
{
    [STAThread]
    private static void Main()
    {
        string folder = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
        string path = Path.Combine(folder, "Kaon", "Todo", "tasks.json");

        using StreamReader page = new(typeof(Program).Assembly.GetManifestResourceStream("Kaon.Todo.Todo.html")!);
        using Application app = new();
        using Window window = new(app, "Kaon To-Do", page.ReadToEnd());
        TodoList list = new(window.Document, path);
        list.Load();
        app.Run(window);
    }
}

using Kaon;

internal static class Program
{
    [STAThread]
    private static void Main()
    {
        using Application app = new();
        using Window window = new(app, "Kaon Counter", """
            <!doctype html>
            <style>
                body {
                    margin: 0; height: 100vh; display: flex; flex-direction: column;
                    align-items: center; justify-content: center; background: #151923;
                    color: #f5f6ff; font-family: sans-serif;
                }
                #value { font-size: 84px; margin-bottom: 20px; }
                button {
                    font-size: 18px; padding: 12px 32px; border: none;
                    border-radius: 8px; background: #9affe0; color: #10251f;
                }
                button:hover { background: #ccffee; }
            </style>
            <div id="value"></div>
            <button>Add one</button>
            """);

        Document document = window.Document;
        Element button = document.QuerySelector("button")!;
        Text value = document.CreateTextNode("0");
        document.GetElementById("value")!.AppendChild(value);

        int count = 0;
        button.Click += (MouseEvent e) => value.TextContent = (++count).ToString();

        app.Run(window);
    }
}

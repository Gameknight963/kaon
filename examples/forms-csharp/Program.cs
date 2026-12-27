using Kaon;

internal static class Program
{
    [STAThread]
    private static void Main()
    {
        using Application app = new();
        using Window window = new(app, "Kaon Forms", """
            <!doctype html>
            <style>
                body {
                    margin: 0; min-height: 100vh; background: #11171d; color: #f2f7fb;
                    display: flex; align-items: center; justify-content: center;
                    font: 16px sans-serif;
                }
                form {
                    width: 360px; padding: 28px; background: #1b242e;
                    border: 1px solid #354452; border-radius: 16px;
                }
                h1 { margin: 0 0 22px; font-size: 26px; }
                label { display: block; color: #bdccda; margin: 14px 0 6px; }
                #username, textarea, select {
                    display: block; box-sizing: border-box; width: 100%;
                    background: #10171e; color: white; border: 1px solid #415163;
                    border-radius: 6px; font: 16px sans-serif; padding: 9px;
                }
                textarea { height: 74px; }
                select option { padding: 3px; }
                select:disabled { color: #8698a9; }
                button {
                    background: #314050; color: white; border: none; border-radius: 7px;
                    margin: 8px 8px 0 0; padding: 10px 18px; font-size: 16px;
                }
                button[type=submit] { background: #95efd6; color: #10251f; }
                #preview { margin: 20px 0 0; line-height: 1.5; color: #a6e9db; }
            </style>
            <form>
                <h1>Player profile</h1>
                <label for="username">Username</label>
                <input id="username" value="John Doe">
                <label for="bio">About me</label>
                <textarea id="bio">Building a desktop app with Kaon.</textarea>
                <label><input type="checkbox" id="visible" checked> Show my status</label>
                <select id="status"><option>Online</option><option>Away</option><option>Busy</option></select>
                <p id="preview"></p>
                <button type="submit">Preview</button>
                <button type="reset">Reset</button>
            </form>
            """);

        Document document = window.Document;
        FormElement form = document.QuerySelector<FormElement>("form")!;
        InputElement username = document.GetElementById<InputElement>("username")!;
        TextAreaElement bio = document.GetElementById<TextAreaElement>("bio")!;
        InputElement visible = document.GetElementById<InputElement>("visible")!;
        SelectElement status = document.GetElementById<SelectElement>("status")!;
        Element preview = document.GetElementById("preview")!;

        visible.Change += (InputEvent e) => status.Disabled = !visible.Checked;
        form.Submitting += (Event e) =>
        {
            e.PreventDefault();
            string name = username.Value.Trim();
            if (name.Length == 0)
            {
                preview.TextContent = "Enter a username first.";
                username.Focus();
                return;
            }

            string presence = visible.Checked ? $" ({status.Value})" : "";
            preview.TextContent = $"{name}{presence} — {bio.Value.Trim()}";
        };
        form.Resetting += (Event e) =>
        {
            status.Disabled = !visible.DefaultChecked;
            preview.TextContent = "";
        };

        username.Focus();
        username.SelectAll();
        app.Run(window);
    }
}

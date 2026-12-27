using Kaon;

internal static partial class Program
{
    private static void UiForms()
    {
        using Application app = new();
        using Window window = new(app, "Kaon forms test", """
            <form>
                <input value="default">
                <textarea>original</textarea>
                <select><option>One</option><option>Two</option></select>
                <button>Save</button>
            </form>
            """);
        Document document = window.Document;
        FormElement form = document.QuerySelector<FormElement>("form")!;
        InputElement input = form.QuerySelector<InputElement>("input")!;
        TextAreaElement area = form.QuerySelector<TextAreaElement>("textarea")!;
        SelectElement select = form.QuerySelector<SelectElement>("select")!;
        input.Value = "before layout";
        area.Value = "a😀b";
        area.SetSelectionRange(1, 3);
        select.SelectedIndex = 1;
        int edits = 0;
        form.Input += (InputEvent e) => ++edits;
        form.Change += (InputEvent e) => ++edits;
        TaskCompletionSource focused = new(TaskCreationOptions.RunContinuationsAsynchronously);
        TaskCompletionSource blurred = new(TaskCreationOptions.RunContinuationsAsynchronously);
        input.Focused += (FocusEvent e) =>
        {
            Check(e.Target == input && document.ActiveElement == input);
            focused.SetResult();
        };
        input.Blurred += (FocusEvent e) =>
        {
            Check(e.Target == input && document.ActiveElement == area);
            blurred.SetResult();
        };
        bool complete = false;
        app.Post(async () =>
        {
            input.Focus();
            await focused.Task.WaitAsync(TimeSpan.FromSeconds(5));
            Check(input.Value == "before layout" && area.GetSelection() == (1, 3));
            Check(select.Value == "Two" && select.QuerySelector("option:checked") == select.GetOption(1));
            input.Value = "after layout";
            input.SelectAll();
            Check(input.GetSelection() == (0, 12));
            area.Focus();
            await blurred.Task.WaitAsync(TimeSpan.FromSeconds(5));
            Check(form.Reset() && edits == 0);
            Check(input.Value == "default" && area.Value == "original" && select.Value == "One");
            complete = true;
            app.Quit();
        });
        app.Run(window);
        Check(complete && window.IsClosed);
    }
}

using System.Text.Json;
using Kaon;

internal sealed class TodoList
{
    private readonly Document _document;
    private readonly string _path;
    private readonly Element _list;
    private readonly InputElement _entry;
    private readonly ButtonElement _clear;
    private readonly Element _error;
    private readonly IReadOnlyList<ButtonElement> _filters;
    private string _filter = "all";

    public TodoList(Document document, string path)
    {
        _document = document;
        _path = path;
        _list = document.QuerySelector("ul")!;
        _entry = document.GetElementById<InputElement>("entry")!;
        _clear = document.GetElementById<ButtonElement>("clear")!;
        _error = document.GetElementById("error")!;
        _filters = document.QuerySelectorAll<ButtonElement>("nav button");

        document.GetElementById("date")!.TextContent = DateTime.Today.ToString("dddd, MMMM d");
        document.QuerySelector("form")!.Submitting += AddTask;
        _entry.Input += (InputEvent e) => UpdateHint();
        foreach (ButtonElement filter in _filters)
            filter.Click += (MouseEvent e) => Filter(filter.Value);

        // One set of handlers covers every row, including tasks added later.
        _list.Change += (InputEvent e) =>
        {
            if (e.Target is InputElement checkbox && checkbox.Type == "checkbox")
            {
                Element row = checkbox.Closest("li")!;
                row.ClassList.Toggle("completed", checkbox.Checked);
                Save();
            }
        };
        _list.DoubleClick += (MouseEvent e) =>
        {
            if (e.Target is Element title && title.Matches(".title"))
                Edit(title);
        };
        _list.KeyDown += (KeyboardEvent e) =>
        {
            if (e.Target is Element title && title.Matches(".title") && e.Key is "Enter" or "F2")
            {
                e.PreventDefault();
                Edit(title);
            }
        };
        _list.Click += (MouseEvent e) =>
        {
            if (e.Target is Element target && target.Closest(".delete") is Element button)
            {
                button.Closest("li")!.Destroy();
                Save();
            }
        };
        _clear.Click += (MouseEvent e) =>
        {
            foreach (Element row in _list.QuerySelectorAll("li.completed"))
                row.Destroy();
            Save();
        };
    }

    public void Load()
    {
        try
        {
            foreach (TodoItem task in TodoStore.Load(_path))
                Append(task);
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException or JsonException)
        {
            // Keep an unreadable file intact instead of replacing it with an empty list.
            _entry.Disabled = true;
            _document.QuerySelector<ButtonElement>("form button")!.Disabled = true;
            _error.TextContent = $"Could not open {_path}. Check the file and restart.";
            Console.Error.WriteLine(error.Message);
        }
        Filter("all");
    }

    private void AddTask(Event e)
    {
        e.PreventDefault();
        string title = _entry.Value.Trim();
        _entry.Value = "";
        UpdateHint();
        _entry.Focus();
        if (title.Length == 0)
            return;

        Append(new(title, false));
        if (_filter == "completed")
            Filter("all");
        Save();
    }

    private void UpdateHint() =>
        _document.GetElementById("hint")!.ClassList.Toggle("hidden", _entry.Value.Length > 0);

    private void Append(TodoItem task)
    {
        Element row = _document.CreateElement("li");
        InputElement checkbox = _document.CreateElement<InputElement>();
        checkbox.Type = "checkbox";
        checkbox.Checked = task.Completed;
        row.ClassList.Toggle("completed", task.Completed);
        row.AppendChild(checkbox);

        Element title = _document.CreateElement("span");
        title.ClassList.Add("title");
        title.SetAttribute("tabindex", "0");
        title.TextContent = task.Title;
        row.AppendChild(title);

        ButtonElement delete = _document.CreateElement<ButtonElement>();
        delete.ClassList.Add("delete");
        delete.SetAttribute("aria-label", "Delete task");
        delete.TextContent = "×";
        row.AppendChild(delete);
        _list.AppendChild(row);
    }

    private void Edit(Element title)
    {
        Element row = title.Closest("li")!;
        InputElement editor = _document.CreateElement<InputElement>();
        editor.ClassList.Add("editor");
        editor.Value = title.TextContent;
        title.ClassList.Add("hidden");
        row.AppendChild(editor);

        void Finish(bool commit)
        {
            string text = editor.Value.Trim();
            editor.Destroy();
            title.ClassList.Remove("hidden");
            if (commit && text.Length > 0 && text != title.TextContent)
            {
                title.TextContent = text;
                Save();
            }
        }

        editor.Blurred += (FocusEvent e) => Finish(true);
        editor.KeyDown += (KeyboardEvent e) =>
        {
            if (e.Key is "Enter" or "Escape")
            {
                e.PreventDefault();
                Finish(e.Key == "Enter");
                title.Focus();
            }
        };
        editor.Focus();
        editor.SelectAll();
    }

    private void Filter(string value)
    {
        _filter = value;
        _list.SetAttribute("class", value);
        foreach (ButtonElement button in _filters)
            button.ClassList.Toggle("selected", button.Value == value);
        Refresh();
    }

    private void Refresh()
    {
        int total = _list.QuerySelectorAll("li").Count;
        int done = _list.QuerySelectorAll("li.completed").Count;
        int remaining = total - done;
        _document.GetElementById("count")!.TextContent = remaining == 1 ? "1 task left" : $"{remaining} tasks left";
        _document.GetElementById("progress")!.SetAttribute("style", $"width: {(total == 0 ? 0 : 100 * done / total)}%");
        _clear.Disabled = done == 0;
        _document.GetElementById("empty")!.TextContent = _filter switch
        {
            "active" when remaining == 0 => "No active tasks.",
            "completed" when done == 0 => "No completed tasks yet.",
            _ when total == 0 => "Add a task to get started.",
            _ => ""
        };
    }

    private void Save()
    {
        Refresh();
        IEnumerable<TodoItem> tasks = _list.QuerySelectorAll("li").Select((Element row) =>
            new TodoItem(row.QuerySelector(".title")!.TextContent, row.ClassList.Contains("completed")));
        try
        {
            TodoStore.Save(_path, tasks);
            _error.TextContent = "";
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException)
        {
            _error.TextContent = "Changes could not be saved. Check folder permissions and disk space.";
            Console.Error.WriteLine(error.Message);
        }
    }
}

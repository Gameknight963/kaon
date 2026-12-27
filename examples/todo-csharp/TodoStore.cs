using System.Text.Json;

internal sealed record TodoItem(string Title, bool Completed);

internal static class TodoStore
{
    public static TodoItem[] Load(string path)
    {
        try
        {
            TodoItem[]? tasks = JsonSerializer.Deserialize<TodoItem[]>(File.ReadAllText(path));
            if (tasks == null || tasks.Any((TodoItem item) =>
                string.IsNullOrWhiteSpace(item?.Title) || item.Title.Contains('\0')))
                throw new JsonException("Invalid task list.");
            return tasks;
        }
        catch (IOException error) when (error is FileNotFoundException or DirectoryNotFoundException)
        {
            return [
                new("Pick up fresh coffee", false),
                new("Book train tickets", false),
                new("Water the plants", true),
                new("Return library books", false)
            ];
        }
    }

    public static void Save(string path, IEnumerable<TodoItem> tasks)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(path)!);
        string temporary = path + ".tmp";
        File.WriteAllText(temporary, JsonSerializer.Serialize(tasks));
        File.Move(temporary, path, overwrite: true);
    }
}

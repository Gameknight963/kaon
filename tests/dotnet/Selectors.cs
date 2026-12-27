using Kaon;

internal static partial class Program
{
    private static void Selectors(Application app)
    {
        using Window window = new(app, "Selectors", """
            <!doctype html>
            <ul><li><label><input type="checkbox">First</label></li></ul>
            <input id="outside">
            """);
        Document document = window.Document;
        Element list = document.QuerySelector("ul")!;
        InputElement first = list.QuerySelector<InputElement>("input")!;
        Element firstRow = first.Closest("li")!;
        Check(first.Closest<InputElement>("input") == first);
        Check(first.Closest<InputElement>("li") == null && first.Closest("ol") == null);
        Check(first.Matches("li input[type=checkbox]") && !first.Matches("label"));
        Check(!first.Matches("[") && first.Closest("[") == null && list.QuerySelectorAll("[").Count == 0);
        Check(document.QuerySelectorAll("html").Single() == document.DocumentElement);
        Check(list.QuerySelectorAll("ul, li").Single() == firstRow);
        Check(list.QuerySelectorAll<InputElement>("*").Single() == first);
        Check(document.QuerySelectorAll<InputElement>("li, input").Count == 2);

        list.Change += (InputEvent e) =>
        {
            if (e.Target is InputElement checkbox)
            {
                Element row = checkbox.Closest("li")!;
                row.ClassList.Toggle("completed", checkbox.Checked);
            }
        };

        Element secondRow = document.CreateElement("li");
        InputElement second = document.CreateElement<InputElement>();
        second.SetAttribute("type", "checkbox");
        secondRow.AppendChild(second);
        list.AppendChild(secondRow);
        Check(list.QuerySelectorAll("li").SequenceEqual([firstRow, secondRow]));
        second.Checked = true;
        second.DispatchEvent("change", bubbles: true);
        second.DispatchEvent("change", bubbles: true);
        IReadOnlyList<Element> completed = list.QuerySelectorAll("li.completed");
        Check(completed.Single() == secondRow && secondRow.ClassList.Contains("completed"));
        second.Checked = false;
        second.DispatchEvent("change", bubbles: true);
        Check(list.QuerySelectorAll(".completed").Count == 0 && !completed[0].Matches(".completed"));

        ClassList classes = secondRow.ClassList;
        secondRow.SetAttribute("class", "one\tone  two");
        Check(classes.Contains("one") && !classes.Contains("one two"));
        classes.Add("café");
        Check(secondRow.GetAttribute("class") == "one two café" && secondRow.Matches(".café"));
        classes.Remove("one");
        Check(!classes.Toggle("two") && classes.Toggle("two"));
        Check(classes.Toggle("a\u00a0b", true) && classes.Contains("a\u00a0b"));
        secondRow.RemoveAttribute("class");
        Check(!classes.Contains("two") && !classes.Toggle("two", false));
        Throws<ArgumentException>(() => classes.Add("a b"));
        Throws<ArgumentException>(() => classes.Remove(""));
        Throws<ArgumentException>(() => classes.Toggle("a\nb"));
        Throws<ArgumentException>(() => list.QuerySelectorAll("li\0label"));
        Task.Run(() => Throws<InvalidOperationException>(() => classes.Add("a"))).GetAwaiter().GetResult();

        secondRow.Remove();
        Check(second.Closest("li") == secondRow && second.Closest("ul") == null);
        Check(secondRow.QuerySelectorAll("input").Single() == second);
        Check(list.QuerySelectorAll("li").Single() == firstRow);
        secondRow.Destroy();
        Check(!completed.Single().IsValid);
        Throws<ObjectDisposedException>(() => classes.Contains("two"));
        Throws<ObjectDisposedException>(() => classes.Add("two"));
        Throws<ObjectDisposedException>(() => secondRow.QuerySelectorAll("*"));
        Throws<ObjectDisposedException>(() => second.Closest("li"));
    }
}

using Kaon;

internal static partial class Program
{
    private static void Forms(Application app)
    {
        using Window window = new(app, "Forms", """
            <form id="profile">
                <input id="title" value="default title">
                <textarea id="bio">original</textarea>
                <input type="checkbox" name="group" id="box" checked>
                <input type="radio" name="group" id="a" checked>
                <input type="radio" name="group" id="b">
                <button value="send">Send</button>
                <select id="colors">
                    <option disabled>Choose one</option>
                    <optgroup label="Colors">
                        <option value="r">Red</option>
                        <option selected> Dark   blue </option>
                    </optgroup>
                </select>
            </form>
            <form id="other"><input type="radio" id="c" name="group" checked></form>
            <input type="radio" id="d" name="group" form="profile">
            """);
        Document document = window.Document;
        FormElement form = document.GetElementById<FormElement>("profile")!;
        InputElement title = document.GetElementById<InputElement>("title")!;
        TextAreaElement bio = form.QuerySelector<TextAreaElement>("textarea")!;
        ButtonElement button = document.QuerySelector<ButtonElement>("button")!;
        Check(title == document.GetElementById("title") && form == title.Parent);
        Check(document.TryGetElementById("title", out InputElement? found) && found.Value == "default title");
        Check(!document.TryGetElementById("title", out ButtonElement? missing) && missing == null);
        Check(document.GetElementById<InputElement>("absent") == null);
        Check(document.QuerySelector<InputElement>("form") == null);
        Check(form.QuerySelector<TextAreaElement>("input") == null);
        Check(button.Value == "send" && button.Type == "submit" && button.Form == form);
        button.Value = "saved";
        Check(button.TextContent == "Send" && button.GetAttribute("value") == "saved");
        Check(document.CreateElement("INPUT") is InputElement);
        Check(document.CreateElement<ButtonElement>().TagName == "button");

        int inputEvents = 0;
        form.Input += (InputEvent e) => ++inputEvents;
        form.Change += (InputEvent e) => ++inputEvents;
        Check(title.Type == "text" && title.DefaultValue == title.Value);
        title.SetAttribute("VALUE", "initial");
        Check(title.Value == "initial");
        title.Value = "a😀b";
        title.DefaultValue = "reset";
        Check(title.Value == "a😀b" && title.GetAttribute("value") == "reset");
        title.Type = "password";
        Check(title == document.GetElementById("title") && title.Value == "a😀b");
        title.SetSelectionRange(1, 3);
        Check(title.SelectionStart == 1 && title.SelectionEnd == 3);
        Throws<ArgumentException>(() => title.SetSelectionRange(2, 3));
        Throws<ArgumentOutOfRangeException>(() => title.SelectionStart = -1);
        Check(title.GetSelection() == (1, 3));
        title.SelectionEnd = 0;
        Check(title.GetSelection() == (0, 0));
        title.SelectionStart = 3;
        Check(title.GetSelection() == (3, 3));
        title.SelectAll();
        Check(title.GetSelection() == (0, 4));
        title.RemoveAttribute("value");
        Check(title.Value == "a😀b" && title.DefaultValue == "");
        title.DefaultValue = "default title";
        Throws<ArgumentException>(() => title.Value = "bad\0text");
        Throws<InvalidOperationException>(() => title.Checked = true);

        Check(document.ActiveElement == null);
        title.Focus();
        Check(document.ActiveElement == title);
        button.Blur();
        Check(document.ActiveElement == title);
        bio.Focus();
        Check(document.ActiveElement == bio);
        bio.ReadOnly = true;
        Check(bio.HasAttribute("readonly") && bio.ReadOnly);
        bio.Disabled = true;
        bio.Focus();
        Check(document.ActiveElement == null && bio.Disabled);
        bio.Disabled = false;
        bio.Focus();
        bio.Blur();
        Check(document.ActiveElement == null);
        bio.DefaultValue = "new default";
        Check(bio.TextContent == bio.Value && bio.Value == "new default");
        bio.Value = new string('x', 512) + "😀\nend";
        bio.SelectAll();
        Check(bio.SelectionEnd == bio.Value.Length);
        bio.TextContent = "reset text";
        Check(bio.Value.Length == 518 && bio.DefaultValue == "reset text");
        bio.SetAttribute("value", "ignored");
        Check(bio.Value.Length == 518 && bio.DefaultValue == "reset text");

        InputElement box = document.GetElementById<InputElement>("box")!;
        InputElement a = document.GetElementById<InputElement>("a")!;
        InputElement b = document.GetElementById<InputElement>("b")!;
        InputElement c = document.GetElementById<InputElement>("c")!;
        InputElement d = document.GetElementById<InputElement>("d")!;
        Check(box.Checked && box.DefaultChecked && box.Value == "on");
        box.Checked = false;
        box.SetAttribute("checked", "true");
        Check(!box.Checked && box.DefaultChecked);
        box.Checked = true;
        Check(a.Checked && !b.Checked && c.Checked && !d.Checked && d.Form == form);
        b.Checked = true;
        Check(!a.Checked && b.Checked && c.Checked && box.Checked);
        d.Checked = true;
        Check(!a.Checked && !b.Checked && c.Checked && d.Checked && box.Checked);
        Check(document.QuerySelector("#profile #a:checked") == null);
        Check(document.QuerySelector("#d:checked") == d);
        Throws<InvalidOperationException>(box.SelectAll);
        InputElement dynamicInput = document.CreateElement<InputElement>();
        dynamicInput.Type = "checkbox";
        dynamicInput.DefaultChecked = true;
        Check(dynamicInput.Checked);
        dynamicInput.Type = "text";
        dynamicInput.Value = "detached";
        dynamicInput.Focus();
        Check(document.ActiveElement == null && dynamicInput.Form == null);
        form.AppendChild(dynamicInput);
        Check(dynamicInput.Form == form && dynamicInput.Value == "detached");
        dynamicInput.Remove();
        Check(dynamicInput.Form == null && dynamicInput.Value == "detached");

        SelectElement colors = document.GetElementById<SelectElement>("colors")!;
        OptionElement red = colors.GetOption(1)!;
        OptionElement blue = colors.GetOption(2)!;
        Check(colors.Length == 3 && colors.GetOption(3) == null);
        Check(colors.SelectedIndex == 2 && colors.Value == "Dark blue");
        Check(blue.Form == form && blue.Selected && blue.DefaultSelected && !red.Selected);
        colors.Value = "r";
        Check(colors.SelectedIndex == 1 && red.Selected && !blue.Selected && blue.DefaultSelected);
        colors.Multiple = true;
        blue.Selected = true;
        Check(colors.Multiple && blue.Selected && red.Selected && colors.Value == "r");
        colors.SelectedIndex = 2;
        Check(!red.Selected && blue.Selected);
        colors.Multiple = false;
        colors.Value = "missing";
        Check(colors.Value == "" && colors.SelectedIndex == -1);
        OptionElement green = document.CreateElement<OptionElement>();
        green.Value = "green";
        colors.AppendChild(green);
        green.Selected = true;
        Check(colors.Value == "green" && colors.SelectedIndex == 3);
        green.Remove();
        Check(colors.SelectedIndex == 1 && colors.Value == "r");
        Check(inputEvents == 0);

        int attempts = 0;
        void CancelReset(Event e)
        {
            Check(e.Cancelable && e.Bubbles && e.Target == form && e.CurrentTarget == form);
            ++attempts;
            Check(form.Reset());
            e.PreventDefault();
        }
        form.Resetting += CancelReset;
        Check(!form.Reset() && attempts == 1 && d.Checked && title.Value == "a😀b");
        form.Resetting -= CancelReset;
        Check(form.Reset());
        Check(title.Value == "default title" && bio.Value == "reset text");
        Check(a.Checked && !b.Checked && c.Checked && !d.Checked && box.Checked);
        Check(colors.SelectedIndex == 2 && blue.Selected && !red.Selected);
        Check(inputEvents == 0);
        title.DefaultValue = "updated";
        Check(title.Value == "updated");
        box.DefaultChecked = false;
        Check(!box.Checked && !box.HasAttribute("checked"));
        Text extra = document.CreateTextNode("!");
        bio.AppendChild(extra);
        Check(bio.Value == "reset text!");
        extra.TextContent = "?";
        Check(bio.Value == "reset text?");
        extra.Remove();
        Check(bio.Value == "reset text");

        int submissions = 0;
        document.Body.Submitting += (Event e) =>
        {
            Check(e.Target == form && e.CurrentTarget == document.Body);
            Check(e.Type == "submit" && e.Cancelable && e.Bubbles);
            ++submissions;
            e.PreventDefault();
        };
        Check(!form.RequestSubmit() && submissions == 1);
        form.Submit();
        Check(submissions == 1);
        FormatException failure = new("reset handler");
        using (form.AddEventListener("reset", (Event e) => throw failure))
            Check(Throws<FormatException>(() => form.Reset()) == failure);
        Check(form.Reset());
        Task.Run(() =>
        {
            Throws<InvalidOperationException>(() => title.Value = "wrong thread");
            Throws<InvalidOperationException>(() => _ = colors.SelectedIndex);
            Throws<InvalidOperationException>(() => form.Reset());
        }).GetAwaiter().GetResult();
        form.Destroy();
        Throws<ObjectDisposedException>(() => _ = title.Value);
        Throws<ObjectDisposedException>(() => box.Checked = false);
        Throws<ObjectDisposedException>(() => form.RequestSubmit());
        Check(!blue.IsValid && d.Form == null);
    }
}

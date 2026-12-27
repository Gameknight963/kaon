using Kaon;

internal static class Swatchbook
{
    private sealed record Palette(string Name, string[] Colors);

    private static readonly Palette[] Palettes =
    [
        new("Coastal fog", ["#12384B", "#246979", "#69ABB3", "#BBD9CF", "#F7DCAD"]),
        new("Late harvest", ["#6F2D2D", "#C94D31", "#F68743", "#FFBE62", "#F5DC9B"]),
        new("Orchid house", ["#332941", "#675281", "#A686BE", "#D9A3C3", "#F5D5D9"]),
        new("Moss garden", ["#1A3E38", "#356557", "#689369", "#AEC581", "#DFEBA7"])
    ];

    [STAThread]
    private static void Main()
    {
        using Application app = new();
        using Window main = Create(app);
        app.Run(main);
    }

    internal static Window Create(Application app)
    {
        app.Resources.AddAssembly(typeof(Swatchbook).Assembly, "pages");
        Window main = new(app, "Swatchbook")
        {
            Size = new(860, 650),
            MinimumSize = new(680, 560),
            Decorated = false
        };
        main.DocumentLoaded += () => Initialize(main);
        main.Navigate("app:///index.html");
        return main;
    }

    private static void Initialize(Window window)
    {
        Document page = window.Document;
        ButtonElement back = page.GetElementById<ButtonElement>("back")!;
        ButtonElement forward = page.GetElementById<ButtonElement>("forward")!;
        back.Disabled = !window.CanGoBack;
        forward.Disabled = !window.CanGoForward;
        back.Click += (MouseEvent e) => window.GoBack();
        forward.Click += (MouseEvent e) => window.GoForward();
        page.GetElementById("minimize")!.Click += (MouseEvent e) => window.Minimized = true;
        page.GetElementById("maximize")!.Click += (MouseEvent e) => window.Maximized = !window.Maximized;
        page.GetElementById("close")!.Click += (MouseEvent e) => window.Close();

        if (page.GetElementById("gallery") is Element gallery)
        {
            for (int i = 0; i < Palettes.Length; ++i)
            {
                Palette palette = Palettes[i];
                Element card = page.CreateElement("a");
                card.ClassName = "card";
                card.SetAttribute("href", $"palette.html?{i}");
                card.InnerHtml = "<div class='strip'></div><div class='caption'></div>";
                foreach (string hex in palette.Colors)
                    card.FirstElementChild!.Append(Chip(page, hex));
                card.LastElementChild!.TextContent = palette.Name;
                gallery.Append(card);
            }
        }
        else
        {
            Palette palette = Palettes[int.Parse(window.Url.Query.AsSpan(1))];
            page.GetElementById("name")!.TextContent = palette.Name;
            Element colors = page.GetElementById("colors")!;
            for (int i = 0; i < palette.Colors.Length; ++i)
            {
                int index = i;
                ButtonElement swatch = page.CreateElement<ButtonElement>();
                swatch.ClassName = "swatch";
                swatch.Append(Chip(page, palette.Colors[i]));
                swatch.Append(palette.Colors[i]);
                swatch.Click += async (MouseEvent e) =>
                {
                    string? hex = await Edit(window, palette.Colors[index]);
                    if (hex == null || !swatch.IsValid)
                        return;
                    palette.Colors[index] = hex;
                    swatch.FirstElementChild!.Style.BackgroundColor = hex;
                    swatch.LastChild!.TextContent = hex;
                };
                colors.Append(swatch);
            }
        }
    }

    private static Element Chip(Document page, string hex)
    {
        Element chip = page.CreateElement("div");
        chip.Style.BackgroundColor = hex;
        return chip;
    }

    private static async Task<string?> Edit(Window owner, string current)
    {
        using Window dialog = new(owner.Application, "Edit swatch")
        {
            Size = new(340, 282),
            Resizable = false
        };
        dialog.Navigate("app:///edit.html");
        Document page = dialog.Document;
        Element preview = page.GetElementById("preview")!;
        InputElement input = page.GetElementById<InputElement>("hex")!;
        ButtonElement apply = page.GetElementById<ButtonElement>("apply")!;
        string? result = null;
        input.Value = current;
        preview.Style.BackgroundColor = current;
        input.Input += (InputEvent e) =>
        {
            string value = input.Value;
            apply.Disabled = value.Length != 7 || value[0] != '#' || !value.Skip(1).All(Uri.IsHexDigit);
            if (!apply.Disabled)
                preview.Style.BackgroundColor = value;
        };
        page.GetElementById("cancel")!.Click += (MouseEvent e) => dialog.Close();
        page.QuerySelector("form")!.Submitting += (Event e) =>
        {
            e.PreventDefault();
            if (!apply.Disabled)
            {
                result = input.Value.ToUpperInvariant();
                dialog.Close();
            }
        };
        input.Focus();
        input.SelectAll();
        await dialog.ShowDialogAsync(owner);
        return result;
    }
}

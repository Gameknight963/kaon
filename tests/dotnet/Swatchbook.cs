using Kaon;
using System.Globalization;

internal static partial class Program
{
    private static void UiSwatchbook()
    {
        using Application app = new();
        using Window main = Swatchbook.Create(app);
        bool finished = false;
        app.Post(async () =>
        {
            await Task.Delay(120);
            Document gallery = main.Document;
            Check(gallery.QuerySelectorAll(".card").Count == 4);
            Check(gallery.QuerySelector("header")!.GetComputedStyle("app-region").Trim() == "drag");
            Check(gallery.GetElementById("close")!.GetComputedStyle("app-region").Trim() == "no-drag");
            Element first = gallery.QuerySelector(".card")!;
            string width = first.GetComputedStyle("width");
            Check(width.EndsWith("px") && double.Parse(width[..^2], CultureInfo.InvariantCulture) > 200);
            main.Navigate(first.GetAttribute("href")!);
            await Task.Delay(120);
            Check(main.Document.GetElementById("name")!.TextContent == "Coastal fog");
            Element swatch = main.Document.QuerySelector(".swatch")!;
            swatch.DispatchEvent("click");
            await Task.Delay(120);
            Window dialog = main.OwnedWindows.Single();
            Check(dialog.IsVisible && dialog.Owner == main);
            InputElement hex = dialog.Document.GetElementById<InputElement>("hex")!;
            ButtonElement apply = dialog.Document.GetElementById<ButtonElement>("apply")!;
            Check(hex.Value == "#12384B");
            hex.Value = "invalid";
            hex.DispatchEvent("input");
            Check(apply.Disabled);
            hex.Value = "#5522bb";
            hex.DispatchEvent("input");
            Check(!apply.Disabled);
            dialog.Document.QuerySelector<FormElement>("form")!.RequestSubmit();
            await Task.Delay(120);
            Check(dialog.IsClosed && main.OwnedWindows.Count == 0);
            Check(swatch.TextContent == "#5522BB");
            main.Document.GetElementById("back")!.DispatchEvent("click");
            Check(main.Document.GetElementById("gallery") != null && main.CanGoForward);
            main.Document.GetElementById("forward")!.DispatchEvent("click");
            Check(main.Document.QuerySelector(".swatch")!.TextContent == "#5522BB");
            finished = true;
            main.Document.GetElementById("close")!.DispatchEvent("click");
        });
        app.Run(main);
        Check(finished && main.IsClosed);
    }
}

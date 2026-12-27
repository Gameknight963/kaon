using Kaon;
using System.Runtime.CompilerServices;

internal static partial class Program
{
    [MethodImpl(MethodImplOptions.NoInlining)]
    private static WeakReference Abandon(Document document)
    {
        Element parent = document.CreateElement("section");
        parent.InnerHtml = "<span>text</span>";
        Element child = parent.Children[0];
        child.Click += (MouseEvent e) => parent.Id = child.TagName;
        document.Body.Append(parent);
        parent.Remove();
        return new(parent);
    }

    [MethodImpl(MethodImplOptions.NoInlining)]
    private static Text RememberDescendant(Document document)
    {
        Element parent = document.CreateElement("section");
        parent.InnerHtml = "<span>text</span>";
        Element child = parent.Children[0];
        parent.AddEventListener("custom", (Event e) => parent.Id = "called");
        document.Body.Append(parent);
        parent.Remove();
        return (Text)child.FirstChild!;
    }

    private static void Tree(Document document)
    {
        Element section = document.CreateElement("section");
        IReadOnlyList<Node> nodes = section.ChildNodes;
        IReadOnlyList<Element> children = section.Children;
        Check(children.Count == 0 && !section.IsConnected);
        document.Body.AppendChild(section);
        StyleDeclaration style = section.Style;
        style.Display = CssDisplay.Flex;
        style.Width = CssLength.Px(120.5);
        style.Position = "relative";
        style.Color = "#abcdef";
        style["--test"] = "red";
        Check(style.Display == CssDisplay.Flex && style.Position == CssPosition.Relative);
        Check(style.Width == "120.5px" && style["--test"].Trim() == "red");
        Check(section.GetComputedStyle("display") == "flex");
        style.SetProperty("padding", "10px 5px", important: true);
        Check(style.PaddingLeft == CssLength.Px(5));
        Check(style.CssText.Contains("!important"));
        Check(style.RemoveProperty("width") == "120.5px" && style.Width == "");
        style.CssText = "app-region: drag; color: red";
        Check(style.AppRegion.ToString().Trim() == "drag" && section.GetComputedStyle("app-region").Trim() == "drag");
        style.AppRegion = CssAppRegion.NoDrag;
        Check(section.GetComputedStyle("app-region").Trim() == "no-drag");
        Check(section.GetAttribute("style")!.Contains("app-region") && !style.CssText.Contains("--kaon"));
        section.RemoveAttribute("style");
        Check(style.CssText == "");
        section.InnerHtml = "prefix<span id='s'>a &amp; b</span>tail<b>end</b>";
        Check(nodes.Count == 4 && children.Count == 2 && section.IsConnected);
        Element span = children[0];
        Element bold = children[1];
        Check(span.Id == "s" && span.TextContent == "a & b");
        Check(section.InnerHtml.Contains("&amp;") && section.OuterHtml.StartsWith("<section>"));
        Check(nodes[0] == section.FirstChild && nodes[3] == section.LastChild);
        Check(nodes[0].NextSibling == span && span.PreviousSibling == nodes[0]);
        Check(bold.PreviousElementSibling == span && span.NextElementSibling == bold);
        Check(section.FirstElementChild == span && section.LastElementChild == bold);
        Check(section.Contains(span) && section.Contains(section) && !span.Contains(section));
        Throws<ArgumentOutOfRangeException>(() => _ = children[2]);
        Throws<ArgumentException>(() => section.ReplaceChildren(span, document.Body));
        Check(nodes.Count == 4);
        section.InsertBefore(bold, span);
        Check(children[0] == bold && children[1] == span);
        Element clone = (Element)span.CloneNode(true);
        Check(clone != span && !clone.IsConnected && clone.TextContent == span.TextContent);
        Check(clone.FirstChild != span.FirstChild && clone.Id == span.Id);
        Check(section.ReplaceChild(clone, bold) == bold && bold.Parent == null);
        section.ReplaceChildren(span, clone, span);
        Check(nodes.Count == 2 && children[0] == clone && children[1] == span);
        Check(section.RemoveChild(span) == span && !span.IsConnected);
        section.Prepend("a");
        clone.After(bold);
        bold.Before(span);
        Check(nodes.Count == 4 && children.Count == 3);
        section.TextContent = "new";
        Check(nodes.Count == 1 && children.Count == 0 && span.Parent == null);
        section.Destroy();

        WeakReference abandoned = Abandon(document);
        Text retained = RememberDescendant(document);
        GC.Collect();
        Check(!abandoned.IsAlive);
        retained.DispatchEvent("custom", bubbles: true);
        Element root = retained.Parent!.ParentElement!;
        Check(root.Id == "called");
        document.Body.Append(root);
        Check(retained.IsConnected);
        root.Destroy();
        Check(!retained.IsValid);
    }
}

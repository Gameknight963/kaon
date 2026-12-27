namespace Kaon;

public partial class Element
{
    private StyleDeclaration? _style;
    public StyleDeclaration Style => _style ??= new(this);

    /// <summary>Resolves layout before reading a computed CSS value.</summary>
    public unsafe string GetComputedStyle(string name)
    {
        CheckAlive();
        ArgumentException.ThrowIfNullOrEmpty(name);
        fixed (byte* key = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
            return Utf8.Read(Handle, StringProperty.ComputedStyle, key) ?? "";
    }
}

/// <summary>Live inline declarations. Use the indexer for any CSS property, including custom properties.</summary>
public sealed class StyleDeclaration
{
    private readonly Element _element;

    internal StyleDeclaration(Element element) => _element = element;

    public string CssText
    {
        get => GetPropertyValue("");
        set => _element.SetAttribute("style", value);
    }

    public string this[string name]
    {
        get => GetPropertyValue(name);
        set => SetProperty(name, value);
    }

    public unsafe string GetPropertyValue(string name)
    {
        _element.CheckAlive();
        fixed (byte* key = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
            return Utf8.Read(_element.Handle, StringProperty.Style, key) ?? "";
    }

    public unsafe void SetProperty(string name, string value, bool important = false)
    {
        _element.CheckAlive();
        ArgumentException.ThrowIfNullOrEmpty(name);
        fixed (byte* key = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
        fixed (byte* bytes = Utf8.Encode(value, stackalloc byte[Utf8.BufferSize]))
            Native.KaonElement_SetStyleProperty(_element.Handle, key, bytes, important ? 1 : 0).Check();
    }

    public unsafe string RemoveProperty(string name)
    {
        ArgumentException.ThrowIfNullOrEmpty(name);
        string previous = GetPropertyValue(name);
        fixed (byte* key = Utf8.Encode(name, stackalloc byte[Utf8.BufferSize]))
            Native.KaonElement_RemoveStyleProperty(_element.Handle, key).Check();
        return previous;
    }

    public CssDisplay Display { get => this["display"]; set => this["display"] = value.ToString(); }
    public CssPosition Position { get => this["position"]; set => this["position"] = value.ToString(); }
    public CssAppRegion AppRegion { get => this["app-region"]; set => this["app-region"] = value.ToString(); }
    public CssOverflow Overflow { get => this["overflow"]; set => this["overflow"] = value.ToString(); }
    public CssOverflow OverflowX { get => this["overflow-x"]; set => this["overflow-x"] = value.ToString(); }
    public CssOverflow OverflowY { get => this["overflow-y"]; set => this["overflow-y"] = value.ToString(); }
    public CssColor Color { get => this["color"]; set => this["color"] = value.ToString(); }
    public CssColor BackgroundColor { get => this["background-color"]; set => this["background-color"] = value.ToString(); }
    public CssColor BorderColor { get => this["border-color"]; set => this["border-color"] = value.ToString(); }
    public CssColor OutlineColor { get => this["outline-color"]; set => this["outline-color"] = value.ToString(); }
    public CssLength Width { get => this["width"]; set => this["width"] = value.ToString(); }
    public CssLength Height { get => this["height"]; set => this["height"] = value.ToString(); }
    public CssLength MinWidth { get => this["min-width"]; set => this["min-width"] = value.ToString(); }
    public CssLength MinHeight { get => this["min-height"]; set => this["min-height"] = value.ToString(); }
    public CssLength MaxWidth { get => this["max-width"]; set => this["max-width"] = value.ToString(); }
    public CssLength MaxHeight { get => this["max-height"]; set => this["max-height"] = value.ToString(); }
    public CssLength Left { get => this["left"]; set => this["left"] = value.ToString(); }
    public CssLength Top { get => this["top"]; set => this["top"] = value.ToString(); }
    public CssLength Right { get => this["right"]; set => this["right"] = value.ToString(); }
    public CssLength Bottom { get => this["bottom"]; set => this["bottom"] = value.ToString(); }
    public CssLength MarginLeft { get => this["margin-left"]; set => this["margin-left"] = value.ToString(); }
    public CssLength MarginRight { get => this["margin-right"]; set => this["margin-right"] = value.ToString(); }
    public CssLength MarginTop { get => this["margin-top"]; set => this["margin-top"] = value.ToString(); }
    public CssLength MarginBottom { get => this["margin-bottom"]; set => this["margin-bottom"] = value.ToString(); }
    public CssLength PaddingLeft { get => this["padding-left"]; set => this["padding-left"] = value.ToString(); }
    public CssLength PaddingRight { get => this["padding-right"]; set => this["padding-right"] = value.ToString(); }
    public CssLength PaddingTop { get => this["padding-top"]; set => this["padding-top"] = value.ToString(); }
    public CssLength PaddingBottom { get => this["padding-bottom"]; set => this["padding-bottom"] = value.ToString(); }
    public CssLength RowGap { get => this["row-gap"]; set => this["row-gap"] = value.ToString(); }
    public CssLength ColumnGap { get => this["column-gap"]; set => this["column-gap"] = value.ToString(); }
    public CssLength FontSize { get => this["font-size"]; set => this["font-size"] = value.ToString(); }
    public CssLength LetterSpacing { get => this["letter-spacing"]; set => this["letter-spacing"] = value.ToString(); }
    public CssLength BorderRadius { get => this["border-radius"]; set => this["border-radius"] = value.ToString(); }
    public CssLength BorderWidth { get => this["border-width"]; set => this["border-width"] = value.ToString(); }
    public CssLength FlexBasis { get => this["flex-basis"]; set => this["flex-basis"] = value.ToString(); }
    public string Background { get => this["background"]; set => this["background"] = value; }
    public string Border { get => this["border"]; set => this["border"] = value; }
    public string Margin { get => this["margin"]; set => this["margin"] = value; }
    public string Padding { get => this["padding"]; set => this["padding"] = value; }
    public string Gap { get => this["gap"]; set => this["gap"] = value; }
    public string Flex { get => this["flex"]; set => this["flex"] = value; }
    public string FlexDirection { get => this["flex-direction"]; set => this["flex-direction"] = value; }
    public string FlexWrap { get => this["flex-wrap"]; set => this["flex-wrap"] = value; }
    public string FlexGrow { get => this["flex-grow"]; set => this["flex-grow"] = value; }
    public string FlexShrink { get => this["flex-shrink"]; set => this["flex-shrink"] = value; }
    public string AlignItems { get => this["align-items"]; set => this["align-items"] = value; }
    public string AlignSelf { get => this["align-self"]; set => this["align-self"] = value; }
    public string JustifyContent { get => this["justify-content"]; set => this["justify-content"] = value; }
    public string GridTemplateColumns { get => this["grid-template-columns"]; set => this["grid-template-columns"] = value; }
    public string GridTemplateRows { get => this["grid-template-rows"]; set => this["grid-template-rows"] = value; }
    public string GridColumn { get => this["grid-column"]; set => this["grid-column"] = value; }
    public string GridRow { get => this["grid-row"]; set => this["grid-row"] = value; }
    public string Font { get => this["font"]; set => this["font"] = value; }
    public string FontFamily { get => this["font-family"]; set => this["font-family"] = value; }
    public string FontWeight { get => this["font-weight"]; set => this["font-weight"] = value; }
    public string LineHeight { get => this["line-height"]; set => this["line-height"] = value; }
    public string TextAlign { get => this["text-align"]; set => this["text-align"] = value; }
    public string TextDecoration { get => this["text-decoration"]; set => this["text-decoration"] = value; }
    public string WhiteSpace { get => this["white-space"]; set => this["white-space"] = value; }
    public string Cursor { get => this["cursor"]; set => this["cursor"] = value; }
    public string UserSelect { get => this["user-select"]; set => this["user-select"] = value; }
    public string PointerEvents { get => this["pointer-events"]; set => this["pointer-events"] = value; }
    public string Opacity { get => this["opacity"]; set => this["opacity"] = value; }
    public string Visibility { get => this["visibility"]; set => this["visibility"] = value; }
    public string BoxSizing { get => this["box-sizing"]; set => this["box-sizing"] = value; }
    public string BoxShadow { get => this["box-shadow"]; set => this["box-shadow"] = value; }
    public string Transform { get => this["transform"]; set => this["transform"] = value; }
    public string Transition { get => this["transition"]; set => this["transition"] = value; }
    public string ZIndex { get => this["z-index"]; set => this["z-index"] = value; }
}

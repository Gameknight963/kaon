using System.Globalization;

namespace Kaon;

public readonly record struct CssDisplay(string Value)
{
    public static implicit operator CssDisplay(string value) => new(value);
    public override string ToString() => Value ?? "";

    public static CssDisplay None => new("none");
    public static CssDisplay Block => new("block");
    public static CssDisplay Inline => new("inline");
    public static CssDisplay InlineBlock => new("inline-block");
    public static CssDisplay Flex => new("flex");
    public static CssDisplay InlineFlex => new("inline-flex");
    public static CssDisplay Grid => new("grid");
    public static CssDisplay InlineGrid => new("inline-grid");
    public static CssDisplay Contents => new("contents");
    public static CssDisplay Table => new("table");
    public static CssDisplay FlowRoot => new("flow-root");
}

public readonly record struct CssPosition(string Value)
{
    public static implicit operator CssPosition(string value) => new(value);
    public override string ToString() => Value ?? "";

    public static CssPosition Static => new("static");
    public static CssPosition Relative => new("relative");
    public static CssPosition Absolute => new("absolute");
    public static CssPosition Fixed => new("fixed");
    public static CssPosition Sticky => new("sticky");
}

public readonly record struct CssAppRegion(string Value)
{
    public static implicit operator CssAppRegion(string value) => new(value);
    public override string ToString() => Value ?? "";

    public static CssAppRegion Drag => new("drag");
    public static CssAppRegion NoDrag => new("no-drag");
}

public readonly record struct CssOverflow(string Value)
{
    public static implicit operator CssOverflow(string value) => new(value);
    public override string ToString() => Value ?? "";

    public static CssOverflow Auto => new("auto");
    public static CssOverflow Visible => new("visible");
    public static CssOverflow Hidden => new("hidden");
    public static CssOverflow Scroll => new("scroll");
    public static CssOverflow Clip => new("clip");
}

public readonly record struct CssLength(string Value)
{
    public static implicit operator CssLength(string value) => new(value);
    public override string ToString() => Value ?? "";

    public static CssLength Auto => new("auto");
    public static CssLength MinContent => new("min-content");
    public static CssLength MaxContent => new("max-content");
    public static CssLength FitContent => new("fit-content");

    private static CssLength Unit(double value, string unit)
    {
        if (!double.IsFinite(value))
            throw new ArgumentOutOfRangeException(nameof(value));
        return new(value.ToString(CultureInfo.InvariantCulture) + unit);
    }

    public static CssLength Px(double value) => Unit(value, "px");
    public static CssLength Percent(double value) => Unit(value, "%");
    public static CssLength Rem(double value) => Unit(value, "rem");
    public static CssLength Em(double value) => Unit(value, "em");
    public static CssLength Vw(double value) => Unit(value, "vw");
    public static CssLength Vh(double value) => Unit(value, "vh");
}

public readonly record struct CssColor(string Value)
{
    public static implicit operator CssColor(string value) => new(value);
    public override string ToString() => Value ?? "";

    public static CssColor Transparent => new("transparent");
    public static CssColor CurrentColor => new("currentcolor");
    public static CssColor Black => new("black");
    public static CssColor White => new("white");
    public static CssColor Rgb(byte red, byte green, byte blue) => new($"rgb({red}, {green}, {blue})");
    public static CssColor FromColor(System.Drawing.Color color) =>
        new($"#{color.R:x2}{color.G:x2}{color.B:x2}{color.A:x2}");
}

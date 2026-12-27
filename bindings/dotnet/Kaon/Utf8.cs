using System.Buffers;
using System.Runtime.InteropServices;
using System.Text;

namespace Kaon;

internal enum StringProperty
{
    Text, TagName, Attribute, InnerHtml, OuterHtml, Style, ComputedStyle,
    InputValue, InputDefaultValue, TextAreaValue, TextAreaDefaultValue, SelectValue, OptionValue
}

internal static unsafe class Utf8
{
    internal const int BufferSize = 256;
    private static readonly UTF8Encoding Encoding = new(false, true);

    internal static string? Decode(byte* value) =>
        value == null ? null : Encoding.GetString(MemoryMarshal.CreateReadOnlySpanFromNullTerminated(value));

    // The returned span includes the NUL. Callers pin it only for the native call.
    internal static Span<byte> Encode(string value, Span<byte> scratch)
    {
        ArgumentNullException.ThrowIfNull(value);
        if (value.Contains('\0'))
            throw new ArgumentException("Kaon strings cannot contain NUL.", nameof(value));

        int length = checked(Encoding.GetByteCount(value) + 1);
        Span<byte> bytes = length <= scratch.Length ? scratch[..length] : new byte[length];
        Encoding.GetBytes(value, bytes);
        bytes[^1] = 0;
        return bytes;
    }

    internal static string? Read(NodeHandle node, StringProperty property, byte* name = null)
    {
        nuint Copy(byte* buffer, nuint size) => property switch
        {
            StringProperty.Style => Native.KaonElement_GetStyleProperty(node, name, buffer, size),
            StringProperty.ComputedStyle => Native.KaonElement_GetComputedStyle(node, name, buffer, size),
            StringProperty.InnerHtml => Native.KaonElement_GetInnerHtml(node, buffer, size),
            StringProperty.OuterHtml => Native.KaonElement_GetOuterHtml(node, buffer, size),
            StringProperty.Text => Native.KaonNode_GetText(node, buffer, size),
            StringProperty.TagName => Native.KaonElement_GetTagName(node, buffer, size),
            StringProperty.Attribute => Native.KaonElement_GetAttribute(node, name, buffer, size),
            StringProperty.InputValue => Native.KaonInputElement_GetValue(node, buffer, size),
            StringProperty.InputDefaultValue => Native.KaonInputElement_GetDefaultValue(node, buffer, size),
            StringProperty.TextAreaValue => Native.KaonTextAreaElement_GetValue(node, buffer, size),
            StringProperty.TextAreaDefaultValue => Native.KaonTextAreaElement_GetDefaultValue(node, buffer, size),
            StringProperty.SelectValue => Native.KaonSelectElement_GetValue(node, buffer, size),
            StringProperty.OptionValue => Native.KaonOptionElement_GetValue(node, buffer, size),
            _ => throw new ArgumentOutOfRangeException(nameof(property))
        };

        byte* small = stackalloc byte[BufferSize];
        nuint length = Copy(small, BufferSize);
        if (length == nuint.MaxValue)
            return null;
        if (length < BufferSize)
            return Encoding.GetString(small, (int)length);

        int size = checked((int)length + 1);
        byte[] rented = ArrayPool<byte>.Shared.Rent(size);
        try
        {
            fixed (byte* buffer = rented)
            {
                if (Copy(buffer, (nuint)size) != length)
                    throw new InvalidOperationException("The native string changed while reading it.");
                return Encoding.GetString(buffer, size - 1);
            }
        }
        finally
        {
            ArrayPool<byte>.Shared.Return(rented);
        }
    }
}

namespace Kaon;

/// <summary>A live view of an element's class attribute. Each operation takes one class name.</summary>
public sealed unsafe class ClassList
{
    private readonly Element _element;

    internal ClassList(Element element) => _element = element;

    public bool Contains(string token)
    {
        _element.CheckAlive();
        fixed (byte* bytes = Utf8.Encode(token, stackalloc byte[Utf8.BufferSize]))
            return Native.KaonClassList_Contains(_element.Handle, bytes) != 0;
    }

    public void Add(string token)
    {
        _element.OwnerDocument.Application.CheckThread();
        fixed (byte* bytes = Utf8.Encode(token, stackalloc byte[Utf8.BufferSize]))
            Native.KaonClassList_Add(_element.Handle, bytes).Check();
    }

    public void Remove(string token)
    {
        _element.OwnerDocument.Application.CheckThread();
        fixed (byte* bytes = Utf8.Encode(token, stackalloc byte[Utf8.BufferSize]))
            Native.KaonClassList_Remove(_element.Handle, bytes).Check();
    }

    /// <summary>Returns whether the class is present after toggling.</summary>
    public bool Toggle(string token)
    {
        _element.OwnerDocument.Application.CheckThread();
        int present;
        fixed (byte* bytes = Utf8.Encode(token, stackalloc byte[Utf8.BufferSize]))
            Native.KaonClassList_Toggle(_element.Handle, bytes, &present).Check();
        return present != 0;
    }

    /// <summary>Ensures the class is present when force is true and absent otherwise.</summary>
    public bool Toggle(string token, bool force)
    {
        if (force)
            Add(token);
        else
            Remove(token);
        return force;
    }
}

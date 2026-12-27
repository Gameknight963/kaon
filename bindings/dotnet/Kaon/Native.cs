using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace Kaon;

internal static unsafe partial class Native
{
    private const string Library = "kaon";

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ApplicationHandle KaonApplication_Create();

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_Run(ApplicationHandle app);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_Post(
        ApplicationHandle app, delegate* unmanaged[Cdecl]<void*, void> callback, void* user);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_PostEx(
        ApplicationHandle app, delegate* unmanaged[Cdecl]<void*, void> callback,
        void* user, delegate* unmanaged[Cdecl]<void*, void> destroy);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_Quit(ApplicationHandle app);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonApplication_Destroy(ApplicationHandle app);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial WindowHandle KaonWindow_Create(ApplicationHandle app, byte* title, byte* html);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial DocumentHandle KaonWindow_GetDocument(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonWindow_Destroy(WindowHandle window);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonDocument_GetDocumentElement(DocumentHandle document);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonDocument_GetBody(DocumentHandle document);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonDocument_GetElementById(DocumentHandle document, byte* id);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonDocument_QuerySelector(DocumentHandle document, byte* selector);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonDocument_QuerySelectorAllAlloc(DocumentHandle document, byte* selector, NodeHandle** elements);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonDocument_CreateElement(DocumentHandle document, byte* tagName);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonDocument_CreateTextNode(DocumentHandle document, byte* text);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonNode_IsValid(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeType KaonNode_GetType(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_AsElement(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonNode_GetParent(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_SetText(NodeHandle node, byte* text);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_SetTextN(NodeHandle node, byte* text, nuint length);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonNode_GetText(NodeHandle node, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonNode_GetTextAlloc(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial void Kaon_Free(void* ptr);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonElement_QuerySelector(NodeHandle element, byte* selector);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_QuerySelectorAllAlloc(NodeHandle element, byte* selector, NodeHandle** elements);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonElement_Matches(NodeHandle element, byte* selector);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonElement_Closest(NodeHandle element, byte* selector);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonClassList_Contains(NodeHandle element, byte* token);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonClassList_Add(NodeHandle element, byte* token);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonClassList_Remove(NodeHandle element, byte* token);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonClassList_Toggle(NodeHandle element, byte* token, int* present);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_GetTagName(NodeHandle element, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonElement_GetTagNameAlloc(NodeHandle element);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonElement_HasAttribute(NodeHandle element, byte* name);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nuint KaonElement_GetAttribute(NodeHandle element, byte* name, byte* buffer, nuint capacity);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonElement_GetAttributeAlloc(NodeHandle element, byte* name);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonElement_SetAttribute(NodeHandle element, byte* name, byte* value);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonElement_RemoveAttribute(NodeHandle element, byte* name);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_Remove(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_AppendChild(NodeHandle parent, NodeHandle child);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_Destroy(NodeHandle node);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ListenerHandle KaonNode_AddEventListener(
        NodeHandle node,
        byte* type,
        delegate* unmanaged[Cdecl]<KaonEvent*, void*, void> callback,
        void* user);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ListenerHandle KaonNode_AddCaptureEventListener(
        NodeHandle node,
        byte* type,
        delegate* unmanaged[Cdecl]<KaonEvent*, void*, void> callback,
        void* user);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ListenerHandle KaonNode_AddEventListenerEx(
        NodeHandle node,
        byte* type,
        delegate* unmanaged[Cdecl]<KaonEvent*, void*, void> callback,
        void* user,
        delegate* unmanaged[Cdecl]<void*, void> destroy);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial ListenerHandle KaonNode_AddCaptureEventListenerEx(
        NodeHandle node,
        byte* type,
        delegate* unmanaged[Cdecl]<KaonEvent*, void*, void> callback,
        void* user,
        delegate* unmanaged[Cdecl]<void*, void> destroy);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_RemoveEventListener(NodeHandle node, ListenerHandle listener);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial Result KaonNode_DispatchEvent(NodeHandle node, byte* type, EventInit* init);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonEvent_GetType(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonEvent_GetTarget(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial NodeHandle KaonEvent_GetCurrentTarget(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial EventPhase KaonEvent_GetPhase(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial void* KaonEvent_GetData(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonEvent_Bubbles(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonEvent_IsCancelable(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonEvent_DefaultPrevented(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial void KaonEvent_PreventDefault(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial void KaonEvent_StopPropagation(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial void KaonEvent_StopImmediatePropagation(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial float KaonMouseEvent_GetClientX(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial float KaonMouseEvent_GetClientY(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonMouseEvent_GetButton(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonKeyboardEvent_GetKey(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonKeyboardEvent_GetCode(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int KaonKeyboardEvent_IsRepeat(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonInputEvent_GetData(KaonEvent* e);

    [LibraryImport(Library)]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* KaonInputEvent_GetValue(KaonEvent* e);
}

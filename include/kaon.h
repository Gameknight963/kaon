#ifndef KAON_H
#define KAON_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Call on the main thread unless otherwise noted. Handles are opaque,
 * copyable values. Zero means creation or lookup failed. Strings are UTF-8
 * and NUL-terminated unless an explicit byte length is supplied. */
typedef struct KaonApplication { uint64_t Id; } KaonApplication;
typedef struct KaonWindow { uint64_t Id; } KaonWindow;
typedef struct KaonImage { uint64_t Id; } KaonImage;
typedef struct KaonDocument { uint64_t Id; } KaonDocument;
typedef struct KaonNode { KaonDocument Document; uint64_t Id; } KaonNode;
/* Element APIs validate the node type at runtime. */
typedef KaonNode KaonElement;

typedef enum KaonNodeType {
    KaonNodeType_Invalid = 0,
    KaonNodeType_Element = 1,
    KaonNodeType_Text = 3
} KaonNodeType;

typedef enum KaonElementKind {
    KaonElementKind_Invalid = 0,
    KaonElementKind_Generic,
    KaonElementKind_Input,
    KaonElementKind_TextArea,
    KaonElementKind_Button,
    KaonElementKind_Select,
    KaonElementKind_Option,
    KaonElementKind_Form
} KaonElementKind;

typedef enum KaonResult {
    KaonOk = 0,
    KaonInvalidHandle,
    KaonInvalidArgument,
    KaonInvalidState,
    KaonError,
    KaonInvalidNodeType,
    KaonDefaultPrevented
} KaonResult;

typedef void (*KaonPostFn)(void *user);
typedef void (*KaonDestroyFn)(void *user);

typedef enum KaonLifecycleEvent {
    KaonLifecycleEvent_Quitting,
    KaonLifecycleEvent_Closing,
    KaonLifecycleEvent_Closed,
    KaonLifecycleEvent_Exited,
    KaonLifecycleEvent_Hidden,
    KaonLifecycleEvent_DocumentLoaded
} KaonLifecycleEvent;

/* Return nonzero to cancel Quitting or Closing. The window is zero for
 * application events. Closed receives the former identity after invalidation.
 * Keep user valid until the handler is replaced or the application destroyed. */
typedef int (*KaonLifecycleFn)(KaonLifecycleEvent event, KaonWindow window, void *user);

/* One application per UI thread. Run once per process. Show schedules a
 * window for presentation. Run stays alive until explicit quit, even without
 * windows. RunWithMainWindow shows mainWindow and quits on its closure. */
KaonApplication KaonApplication_Create(void);
KaonResult KaonApplication_SetLifecycleHandler(KaonApplication app, KaonLifecycleFn callback, void *user);
size_t KaonApplication_GetWindowCount(KaonApplication app);
KaonWindow KaonApplication_GetWindow(KaonApplication app, size_t index);
KaonResult KaonApplication_Run(KaonApplication app);
KaonResult KaonApplication_RunWithMainWindow(KaonApplication app, KaonWindow mainWindow);
/* Thread-safe. Queue a callback on the UI thread, in submission order, never
 * inline. Posts before Run wait for window creation. Once shutdown begins,
 * new posts return KaonInvalidState and pending callbacks are discarded.
 * On success, keep user valid for the UI thread. PostEx calls destroy(user),
 * if supplied, exactly once on that thread after execution or cancellation.
 * On failure neither callback runs. Never throw across the ABI. */
KaonResult KaonApplication_Post(KaonApplication app, KaonPostFn callback, void *user);
KaonResult KaonApplication_PostEx(KaonApplication app, KaonPostFn callback, void *user, KaonDestroyFn destroy);
/* Request that all windows close after the current callback returns.
 * Repeated requests during Run are harmless. Outside Run this returns
 * KaonInvalidState. Run returns KaonOk on normal shutdown; the caller
 * still owns the application and the process continues. */
KaonResult KaonApplication_Quit(KaonApplication app);
/* ForceQuit bypasses cancellation but still delivers Closed and Exited. */
KaonResult KaonApplication_ForceQuit(KaonApplication app);
KaonResult KaonApplication_Destroy(KaonApplication app);

/* Close and Quit return KaonDefaultPrevented on cancellation. Destroy
 * bypasses cancellation. While running, release occurs after dispatch.
 * Closing an owner also closes its owned windows. Hide ends modality. */
KaonWindow KaonWindow_Create(KaonApplication app, const char *title, const char *html);
KaonDocument KaonWindow_GetDocument(KaonWindow window);
KaonResult KaonWindow_Show(KaonWindow window);
KaonResult KaonWindow_Hide(KaonWindow window);
int KaonWindow_IsVisible(KaonWindow window);
KaonResult KaonWindow_ShowDialog(KaonWindow window, KaonWindow owner);
size_t KaonWindow_GetOwnedWindowCount(KaonWindow window);
KaonWindow KaonWindow_GetOwnedWindow(KaonWindow window, size_t index);
KaonWindow KaonWindow_GetOwner(KaonWindow window);
KaonResult KaonWindow_SetOwner(KaonWindow window, KaonWindow owner);
KaonResult KaonWindow_Close(KaonWindow window);
KaonResult KaonWindow_Destroy(KaonWindow window);

/* Resource lookup runs synchronously on the UI thread. path is decoded
 * relative to app:///. Copy data into response during this call only.
 * A missing response falls through to the optional directory. Do not
 * reenter Kaon from a provider except to call SetBytes. */
typedef struct KaonResourceResponse KaonResourceResponse;
typedef void (*KaonResourceProviderFn)(const char *path, KaonResourceResponse *response, void *user);
KaonResult KaonApplication_SetResourceProvider(KaonApplication app, KaonResourceProviderFn provider, void *user);
KaonResult KaonApplication_SetResourceDirectory(KaonApplication app, const char *path);
KaonResult KaonResourceResponse_SetBytes(KaonResourceResponse *response, const uint8_t *bytes, size_t length);

/* A full load invalidates the old document and raises DocumentLoaded.
 * LoadHtml accepts trusted markup and an optional absolute file: or app: base.
 * LoadFile resolves relative paths against the process working directory.
 * Navigate resolves a local URL against the current document. */
KaonResult KaonWindow_LoadHtml(KaonWindow window, const char *html, const char *baseUrl);
KaonResult KaonWindow_LoadFile(KaonWindow window, const char *path);
KaonResult KaonWindow_Navigate(KaonWindow window, const char *url);
char *KaonWindow_GetUrlAlloc(KaonWindow window);
size_t KaonWindow_GetUrl(KaonWindow window, char *buffer, size_t capacity);
int KaonWindow_CanGoBack(KaonWindow window);
int KaonWindow_CanGoForward(KaonWindow window);
KaonResult KaonWindow_GoBack(KaonWindow window);
KaonResult KaonWindow_GoForward(KaonWindow window);
KaonResult KaonWindow_Reload(KaonWindow window);
/* Invoked after the DOM click unless prevented. Return nonzero to handle
 * the resolved link. HTTP(S) otherwise opens in the system browser. */
typedef int (*KaonLinkFn)(KaonWindow window, const char *url, void *user);
KaonResult KaonWindow_SetLinkHandler(KaonWindow window, KaonLinkFn callback, void *user);

/* Immutable, thread-safe images. Each creation, Retain and GetIcon returns
 * a separate handle to release. SetIcon keeps a reference and accepts zero
 * to reset. Decoders support PNG, BMP and ICO. RGBA uses packed RGBA8 rows. */
KaonImage KaonImage_FromBytes(const uint8_t *data, size_t length);
KaonImage KaonImage_FromFile(const char *path);
KaonImage KaonImage_FromRgba(const uint8_t *data, size_t length, uint32_t width, uint32_t height);
KaonImage KaonImage_Retain(KaonImage image);
KaonResult KaonImage_Release(KaonImage image);
uint32_t KaonImage_GetWidth(KaonImage image);
uint32_t KaonImage_GetHeight(KaonImage image);
/* Returns required bytes or SIZE_MAX for an invalid handle. No partial copies. */
size_t KaonImage_CopyRgba(KaonImage image, uint8_t *buffer, size_t capacity);
KaonImage KaonWindow_GetIcon(KaonWindow window);
KaonResult KaonWindow_SetIcon(KaonWindow window, KaonImage image);

/* Size is the client area. FrameSize includes native decorations. Physical
 * values are pixels. Before presentation scale is 1 and frame equals client.
 * Zero minimum or maximum size clears that constraint. */
typedef struct KaonSize { float Width, Height; } KaonSize;
typedef struct KaonPhysicalSize { int32_t Width, Height; } KaonPhysicalSize;
typedef struct KaonPoint { float X, Y; } KaonPoint;
typedef struct KaonPhysicalPoint { int32_t X, Y; } KaonPhysicalPoint;

KaonResult KaonWindow_Focus(KaonWindow window);
int KaonWindow_IsFocused(KaonWindow window);
char *KaonWindow_GetTitleAlloc(KaonWindow window);
size_t KaonWindow_GetTitle(KaonWindow window, char *buffer, size_t capacity);
KaonResult KaonWindow_SetTitle(KaonWindow window, const char *title);
KaonSize KaonWindow_GetSize(KaonWindow window);
KaonResult KaonWindow_SetSize(KaonWindow window, KaonSize value);
KaonSize KaonWindow_GetFrameSize(KaonWindow window);
KaonPhysicalSize KaonWindow_GetPhysicalSize(KaonWindow window);
KaonResult KaonWindow_SetPhysicalSize(KaonWindow window, KaonPhysicalSize value);
KaonPhysicalSize KaonWindow_GetPhysicalFrameSize(KaonWindow window);
KaonPoint KaonWindow_GetPosition(KaonWindow window);
KaonResult KaonWindow_SetPosition(KaonWindow window, KaonPoint value);
KaonPhysicalPoint KaonWindow_GetPhysicalPosition(KaonWindow window);
KaonResult KaonWindow_SetPhysicalPosition(KaonWindow window, KaonPhysicalPoint value);
KaonSize KaonWindow_GetMinimumSize(KaonWindow window);
KaonResult KaonWindow_SetMinimumSize(KaonWindow window, KaonSize value);
KaonSize KaonWindow_GetMaximumSize(KaonWindow window);
KaonResult KaonWindow_SetMaximumSize(KaonWindow window, KaonSize value);
double KaonWindow_GetOpacity(KaonWindow window);
KaonResult KaonWindow_SetOpacity(KaonWindow window, double value);
double KaonWindow_GetScaleFactor(KaonWindow window);
int KaonWindow_GetResizable(KaonWindow window);
KaonResult KaonWindow_SetResizable(KaonWindow window, int value);
int KaonWindow_GetDecorated(KaonWindow window);
KaonResult KaonWindow_SetDecorated(KaonWindow window, int value);
int KaonWindow_GetAlwaysOnTop(KaonWindow window);
KaonResult KaonWindow_SetAlwaysOnTop(KaonWindow window, int value);
int KaonWindow_GetTransparent(KaonWindow window);
KaonResult KaonWindow_SetTransparent(KaonWindow window, int value);
int KaonWindow_GetIgnoreMouseEvents(KaonWindow window);
KaonResult KaonWindow_SetIgnoreMouseEvents(KaonWindow window, int value);
int KaonWindow_GetFullscreen(KaonWindow window);
KaonResult KaonWindow_SetFullscreen(KaonWindow window, int value);
int KaonWindow_GetMaximized(KaonWindow window);
KaonResult KaonWindow_SetMaximized(KaonWindow window, int value);
int KaonWindow_GetMinimized(KaonWindow window);
KaonResult KaonWindow_SetMinimized(KaonWindow window, int value);

KaonElement KaonDocument_GetDocumentElement(KaonDocument document);
KaonElement KaonDocument_GetBody(KaonDocument document);
KaonElement KaonDocument_GetElementById(KaonDocument document, const char *id);
KaonElement KaonDocument_QuerySelector(KaonDocument document, const char *selector);
/* New nodes start detached and belong to the document. */
KaonElement KaonDocument_CreateElement(KaonDocument document, const char *tagName);
KaonNode KaonDocument_CreateTextNode(KaonDocument document, const char *text);

int KaonNode_IsValid(KaonNode node);
KaonNodeType KaonNode_GetType(KaonNode node);
/* Returns a zero handle for text nodes and invalid handles. */
KaonElement KaonNode_AsElement(KaonNode node);
/* The document element and detached nodes have no parent node. */
KaonNode KaonNode_GetParent(KaonNode node);
/* The live tree exposes elements and text. Indexes are zero-based. */
size_t KaonNode_GetChildNodeCount(KaonNode node);
KaonNode KaonNode_GetChildNode(KaonNode node, size_t index);
size_t KaonElement_GetChildElementCount(KaonElement element);
KaonElement KaonElement_GetChild(KaonElement element, size_t index);
KaonNode KaonNode_GetFirstChild(KaonNode node);
KaonNode KaonNode_GetLastChild(KaonNode node);
KaonElement KaonElement_GetFirstElementChild(KaonElement element);
KaonElement KaonElement_GetLastElementChild(KaonElement element);
KaonNode KaonNode_GetNextSibling(KaonNode node);
KaonNode KaonNode_GetPreviousSibling(KaonNode node);
KaonElement KaonNode_GetNextElementSibling(KaonNode node);
KaonElement KaonNode_GetPreviousElementSibling(KaonNode node);
int KaonNode_IsConnected(KaonNode node);
int KaonNode_Contains(KaonNode node, KaonNode other);
KaonNode KaonNode_CloneNode(KaonNode node, int deep);
/* InsertBefore with a zero reference appends. Replacement detaches prior
 * children. Their handles and listeners survive until explicitly destroyed
 * or the containing document is released. Clones exclude listeners. */
KaonResult KaonNode_InsertBefore(KaonNode parent, KaonNode child, KaonNode reference);
KaonResult KaonNode_ReplaceChild(KaonNode parent, KaonNode child, KaonNode oldChild);
KaonResult KaonNode_RemoveChild(KaonNode parent, KaonNode child);
KaonResult KaonNode_ReplaceChildren(KaonNode parent, const KaonNode *children, size_t count);
size_t KaonElement_GetInnerHtml(KaonElement element, char *buffer, size_t capacity);
size_t KaonElement_GetOuterHtml(KaonElement element, char *buffer, size_t capacity);
KaonResult KaonElement_SetInnerHtml(KaonElement element, const char *html);
char *KaonElement_GetInnerHtmlAlloc(KaonElement element);
char *KaonElement_GetOuterHtmlAlloc(KaonElement element);

/* CSS names use hyphens. An empty property name reads the whole inline
 * declaration block. An empty value removes a property. */
size_t KaonElement_GetStyleProperty(KaonElement element, const char *name, char *buffer, size_t capacity);
char *KaonElement_GetStylePropertyAlloc(KaonElement element, const char *name);
size_t KaonElement_GetComputedStyle(KaonElement element, const char *name, char *buffer, size_t capacity);
char *KaonElement_GetComputedStyleAlloc(KaonElement element, const char *name);
KaonResult KaonElement_SetStyleProperty(KaonElement element, const char *name, const char *value, int important);
KaonResult KaonElement_RemoveStyleProperty(KaonElement element, const char *name);

/* Setters update text nodes in place or replace an element's children.
 * SetTextN reads exactly length bytes without a terminator.
 * Embedded NULs and invalid UTF-8 are
 * rejected. Passing NULL with length zero clears the text. */
KaonResult KaonNode_SetText(KaonNode node, const char *text);
KaonResult KaonNode_SetTextN(KaonNode node, const char *text, size_t length);

/* Returns the full descendant text length in bytes, excluding the NUL, or
 * SIZE_MAX on failure. Pass NULL, 0 to measure. With capacity > 0, buffer
 * must be writable and receives a NUL-terminated UTF-8 prefix (empty on
 * failure). A result >= capacity means the full string did not fit. */
size_t KaonNode_GetText(KaonNode node, char *buffer, size_t capacity);

/* Returns an independent copy, including for empty text, or NULL on failure.
 * The caller must release the copy with Kaon_Free, even after app destruction. */
char *KaonNode_GetTextAlloc(KaonNode node);
/* Accepts NULL or a live allocation returned by Kaon. */
void Kaon_Free(void *ptr);

/* Selectors search descendants only. A miss or invalid selector returns zero.
 * HTML tag names are lowercase. String getters follow GetText
 * and GetTextAlloc. Missing attributes return SIZE_MAX or NULL, respectively. */
KaonElement KaonElement_QuerySelector(KaonElement element, const char *selector);
size_t KaonElement_GetTagName(KaonElement element, char *buffer, size_t capacity);
char *KaonElement_GetTagNameAlloc(KaonElement element);
int KaonElement_HasAttribute(KaonElement element, const char *name);
size_t KaonElement_GetAttribute(KaonElement element, const char *name, char *buffer, size_t capacity);
char *KaonElement_GetAttributeAlloc(KaonElement element, const char *name);
KaonResult KaonElement_SetAttribute(KaonElement element, const char *name, const char *value);
KaonResult KaonElement_RemoveAttribute(KaonElement element, const char *name);

/* Closest tests the element itself before its ancestors. Invalid CSS
 * selectors behave like a miss for all selector operations. */
int KaonElement_Matches(KaonElement element, const char *selector);
KaonElement KaonElement_Closest(KaonElement element, const char *selector);

/* Snapshot in tree order. Return the total match count, or SIZE_MAX on
 * failure. Capacity counts elements. Pass NULL, 0 to measure. The buffer
 * receives up to capacity handles. Alloc variants set *elements to NULL
 * for zero matches or failure. Free the array with Kaon_Free. The document
 * continues to own the nodes, and destroying a node invalidates its handle. */
size_t KaonDocument_QuerySelectorAll(KaonDocument document, const char *selector, KaonElement *buffer, size_t capacity);
size_t KaonDocument_QuerySelectorAllAlloc(KaonDocument document, const char *selector, KaonElement **elements);
size_t KaonElement_QuerySelectorAll(KaonElement element, const char *selector, KaonElement *buffer, size_t capacity);
size_t KaonElement_QuerySelectorAllAlloc(KaonElement element, const char *selector, KaonElement **elements);

/* Each operation uses one case-sensitive class name. Mutations reject
 * empty tokens and ASCII whitespace. Add and Remove are idempotent.
 * Toggle optionally writes the resulting membership to *present. */
int KaonClassList_Contains(KaonElement element, const char *token);
KaonResult KaonClassList_Add(KaonElement element, const char *token);
KaonResult KaonClassList_Remove(KaonElement element, const char *token);
KaonResult KaonClassList_Toggle(KaonElement element, const char *token, int *present);

/* Specialized APIs accept the same handle as KaonElement. They validate
 * the HTML tag at runtime and return KaonInvalidNodeType for a mismatch.
 * A change to an input's type does not change its kind or its identity. */
KaonElementKind KaonElement_GetKind(KaonElement element);
KaonElement KaonDocument_GetActiveElement(KaonDocument document);
KaonResult KaonElement_Focus(KaonElement element);
KaonResult KaonElement_Blur(KaonElement element);

/* Returns zero when the control has no form owner. Disabled and read-only
 * are boolean attributes, so presence (including an empty value) is true. */
KaonElement KaonFormControl_GetForm(KaonElement element);
KaonResult KaonFormControl_GetDisabled(KaonElement element, int *disabled);
KaonResult KaonFormControl_SetDisabled(KaonElement element, int disabled);
KaonResult KaonTextControl_GetReadOnly(KaonElement element, int *readOnly);
KaonResult KaonTextControl_SetReadOnly(KaonElement element, int readOnly);

/* Value and checkedness are live state. Defaults reflect markup and are
 * restored by reset. Writing a property does not fire input or change.
 * String getters follow the GetText and GetTextAlloc ownership rules. */
size_t KaonInputElement_GetValue(KaonElement element, char *buffer, size_t capacity);
char *KaonInputElement_GetValueAlloc(KaonElement element);
KaonResult KaonInputElement_SetValue(KaonElement element, const char *value);
size_t KaonInputElement_GetDefaultValue(KaonElement element, char *buffer, size_t capacity);
char *KaonInputElement_GetDefaultValueAlloc(KaonElement element);
KaonResult KaonInputElement_SetDefaultValue(KaonElement element, const char *value);

size_t KaonTextAreaElement_GetValue(KaonElement element, char *buffer, size_t capacity);
char *KaonTextAreaElement_GetValueAlloc(KaonElement element);
KaonResult KaonTextAreaElement_SetValue(KaonElement element, const char *value);
size_t KaonTextAreaElement_GetDefaultValue(KaonElement element, char *buffer, size_t capacity);
char *KaonTextAreaElement_GetDefaultValueAlloc(KaonElement element);
KaonResult KaonTextAreaElement_SetDefaultValue(KaonElement element, const char *value);

size_t KaonSelectElement_GetValue(KaonElement element, char *buffer, size_t capacity);
char *KaonSelectElement_GetValueAlloc(KaonElement element);
KaonResult KaonSelectElement_SetValue(KaonElement element, const char *value);

size_t KaonOptionElement_GetValue(KaonElement element, char *buffer, size_t capacity);
char *KaonOptionElement_GetValueAlloc(KaonElement element);
KaonResult KaonOptionElement_SetValue(KaonElement element, const char *value);

/* Checkedness is available on checkbox and radio inputs. */
KaonResult KaonInputElement_GetChecked(KaonElement element, int *checked);
KaonResult KaonInputElement_SetChecked(KaonElement element, int checked);
KaonResult KaonInputElement_GetDefaultChecked(KaonElement element, int *checked);
KaonResult KaonInputElement_SetDefaultChecked(KaonElement element, int checked);

/* Half-open selection in UTF-8 bytes or UTF-16 code units. Applies to
 * text, search, tel, url, password and textarea. Offsets beyond the end
 * clamp to the length. Splitting a Unicode scalar is invalid. */
typedef enum KaonTextUnit {
    KaonTextUnit_Utf8,
    KaonTextUnit_Utf16
} KaonTextUnit;

KaonResult KaonTextControl_GetSelection(KaonElement element, KaonTextUnit unit, size_t *start, size_t *end);
KaonResult KaonTextControl_SetSelectionRange(KaonElement element, KaonTextUnit unit, size_t start, size_t end);
KaonResult KaonTextControl_SelectAll(KaonElement element);

/* Options are in tree order, including those in optgroups. SelectedIndex
 * is -1 for no selection. Setting an unmatched index or value clears it. */
KaonResult KaonSelectElement_GetLength(KaonElement element, int *length);
KaonElement KaonSelectElement_GetOption(KaonElement element, int index);
KaonResult KaonSelectElement_GetSelectedIndex(KaonElement element, int *index);
KaonResult KaonSelectElement_SetSelectedIndex(KaonElement element, int index);
KaonResult KaonSelectElement_GetMultiple(KaonElement element, int *multiple);
KaonResult KaonSelectElement_SetMultiple(KaonElement element, int multiple);
KaonResult KaonOptionElement_GetSelected(KaonElement element, int *selected);
KaonResult KaonOptionElement_SetSelected(KaonElement element, int selected);
KaonResult KaonOptionElement_GetDefaultSelected(KaonElement element, int *selected);
KaonResult KaonOptionElement_SetDefaultSelected(KaonElement element, int selected);

/* Reset and RequestSubmit dispatch a bubbling, cancelable event before
 * their default action and return KaonDefaultPrevented if canceled.
 * Submit invokes Blitz's submission path directly, without a submit event. */
KaonResult KaonFormElement_Reset(KaonElement element);
KaonResult KaonFormElement_RequestSubmit(KaonElement element);
KaonResult KaonFormElement_Submit(KaonElement element);

/* Remove detaches without destroying. AppendChild moves an existing subtree
 * under an element in the same document. Destroy invalidates every handle
 * in the subtree. */
KaonResult KaonNode_Remove(KaonNode node);
KaonResult KaonNode_AppendChild(KaonNode parent, KaonNode child);
KaonResult KaonNode_Destroy(KaonNode node);

/* Optional names for built-in events. Custom names are case-sensitive UTF-8. */
#define KAON_EVENT_POINTERMOVE "pointermove"
#define KAON_EVENT_POINTERDOWN "pointerdown"
#define KAON_EVENT_POINTERUP "pointerup"
#define KAON_EVENT_POINTERCANCEL "pointercancel"
#define KAON_EVENT_GOTPOINTERCAPTURE "gotpointercapture"
#define KAON_EVENT_LOSTPOINTERCAPTURE "lostpointercapture"
#define KAON_EVENT_POINTERENTER "pointerenter"
#define KAON_EVENT_POINTERLEAVE "pointerleave"
#define KAON_EVENT_POINTEROVER "pointerover"
#define KAON_EVENT_POINTEROUT "pointerout"
#define KAON_EVENT_MOUSEMOVE "mousemove"
#define KAON_EVENT_MOUSEDOWN "mousedown"
#define KAON_EVENT_MOUSEUP "mouseup"
#define KAON_EVENT_MOUSEENTER "mouseenter"
#define KAON_EVENT_MOUSELEAVE "mouseleave"
#define KAON_EVENT_MOUSEOVER "mouseover"
#define KAON_EVENT_MOUSEOUT "mouseout"
#define KAON_EVENT_TOUCHSTART "touchstart"
#define KAON_EVENT_TOUCHMOVE "touchmove"
#define KAON_EVENT_TOUCHEND "touchend"
#define KAON_EVENT_TOUCHCANCEL "touchcancel"
#define KAON_EVENT_SCROLL "scroll"
#define KAON_EVENT_SCROLLEND "scrollend"
#define KAON_EVENT_WHEEL "wheel"
#define KAON_EVENT_RESIZE "resize"
#define KAON_EVENT_WINDOWRESIZE "windowresize"
#define KAON_EVENT_CLICK "click"
#define KAON_EVENT_AUXCLICK "auxclick"
#define KAON_EVENT_CONTEXTMENU "contextmenu"
#define KAON_EVENT_DBLCLICK "dblclick"
#define KAON_EVENT_KEYPRESS "keypress"
#define KAON_EVENT_KEYDOWN "keydown"
#define KAON_EVENT_KEYUP "keyup"
#define KAON_EVENT_BEFOREINPUT "beforeinput"
#define KAON_EVENT_COPY "copy"
#define KAON_EVENT_CUT "cut"
#define KAON_EVENT_PASTE "paste"
#define KAON_EVENT_INPUT "input"
#define KAON_EVENT_CHANGE "change"
#define KAON_EVENT_SELECT "select"
#define KAON_EVENT_SELECTSTART "selectstart"
#define KAON_EVENT_WINDOWFOCUS "windowfocus"
#define KAON_EVENT_WINDOWBLUR "windowblur"
#define KAON_EVENT_SELECTIONCHANGE "selectionchange"
#define KAON_EVENT_COMPOSITION "composition"
#define KAON_EVENT_COMPOSITIONSTART "compositionstart"
#define KAON_EVENT_COMPOSITIONUPDATE "compositionupdate"
#define KAON_EVENT_COMPOSITIONEND "compositionend"
#define KAON_EVENT_FOCUS "focus"
#define KAON_EVENT_BLUR "blur"
#define KAON_EVENT_FOCUSIN "focusin"
#define KAON_EVENT_FOCUSOUT "focusout"
#define KAON_EVENT_DRAGENTER "dragenter"
#define KAON_EVENT_DRAGOVER "dragover"
#define KAON_EVENT_DRAGLEAVE "dragleave"
#define KAON_EVENT_DROP "drop"
#define KAON_EVENT_ANIMATIONSTART "animationstart"
#define KAON_EVENT_ANIMATIONITERATION "animationiteration"
#define KAON_EVENT_ANIMATIONEND "animationend"
#define KAON_EVENT_ANIMATIONCANCEL "animationcancel"
#define KAON_EVENT_TRANSITIONRUN "transitionrun"
#define KAON_EVENT_TRANSITIONSTART "transitionstart"
#define KAON_EVENT_TRANSITIONEND "transitionend"
#define KAON_EVENT_TRANSITIONCANCEL "transitioncancel"
#define KAON_EVENT_SUBMIT "submit"
#define KAON_EVENT_RESET "reset"
#define KAON_EVENT_LOAD "load"
#define KAON_EVENT_ERROR "error"
#define KAON_EVENT_APPLEKEYBINDING "applekeybinding"

typedef struct KaonListener { uint64_t Id; } KaonListener;
typedef struct KaonEvent KaonEvent;
typedef enum KaonEventPhase {
    KaonEventPhase_Capture = 1,
    KaonEventPhase_Target,
    KaonEventPhase_Bubble
} KaonEventPhase;

typedef struct KaonEventInit {
    int Bubbles;
    int Cancelable;
    void *Data;
} KaonEventInit;

/* Events and strings from event getters are borrowed during the callback.
 * Keep user alive until removal or node destruction. Never throw across the ABI.
 * Each registration returns a distinct handle, or zero on failure. Listeners
 * added during dispatch start on the next event. Removal takes effect immediately. */
typedef void (*KaonEventFn)(KaonEvent *event, void *user);
KaonListener KaonNode_AddEventListener(KaonNode node, const char *type, KaonEventFn callback, void *user);
KaonListener KaonNode_AddCaptureEventListener(KaonNode node, const char *type, KaonEventFn callback, void *user);
/* After successful registration, Kaon calls destroy(user), if supplied, once
 * the listener is removed and its last active callback returns. This includes
 * removal during teardown. A failed registration leaves user with the caller. */
KaonListener KaonNode_AddEventListenerEx(KaonNode node, const char *type, KaonEventFn callback, void *user, KaonDestroyFn destroy);
KaonListener KaonNode_AddCaptureEventListenerEx(KaonNode node, const char *type, KaonEventFn callback, void *user, KaonDestroyFn destroy);
KaonResult KaonNode_RemoveEventListener(KaonNode node, KaonListener listener);

/* Synchronous listener dispatch without native default actions. NULL init
 * means zero flags and no data. Data is borrowed until dispatch returns.
 * Returns KaonDefaultPrevented if canceled, KaonOk otherwise, or an error. */
KaonResult KaonNode_DispatchEvent(KaonNode node, const char *type, const KaonEventInit *init);

const char *KaonEvent_GetType(const KaonEvent *event);
KaonNode KaonEvent_GetTarget(const KaonEvent *event);
KaonNode KaonEvent_GetCurrentTarget(const KaonEvent *event);
KaonEventPhase KaonEvent_GetPhase(const KaonEvent *event);
void *KaonEvent_GetData(const KaonEvent *event);
int KaonEvent_Bubbles(const KaonEvent *event);
int KaonEvent_IsCancelable(const KaonEvent *event);
int KaonEvent_DefaultPrevented(const KaonEvent *event);
void KaonEvent_PreventDefault(KaonEvent *event);
void KaonEvent_StopPropagation(KaonEvent *event);
void KaonEvent_StopImmediatePropagation(KaonEvent *event);

/* Native event details. Unavailable strings return NULL, coordinates return
 * zero and button returns -1. Input events provide the current value,
 * beforeinput and composition events provide the edit data. */
float KaonMouseEvent_GetClientX(const KaonEvent *event);
float KaonMouseEvent_GetClientY(const KaonEvent *event);
int KaonMouseEvent_GetButton(const KaonEvent *event);
const char *KaonKeyboardEvent_GetKey(const KaonEvent *event);
const char *KaonKeyboardEvent_GetCode(const KaonEvent *event);
int KaonKeyboardEvent_IsRepeat(const KaonEvent *event);
const char *KaonInputEvent_GetData(const KaonEvent *event);
const char *KaonInputEvent_GetValue(const KaonEvent *event);

#ifdef __cplusplus
}
#endif
#endif

#ifndef KAON_H
#define KAON_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Call on the main thread. Handles are opaque, copyable values. Zero means
 * creation or lookup failed. Strings are UTF-8 and NUL-terminated unless
 * an explicit byte length is supplied. */
typedef struct KaonApplication { uint64_t Id; } KaonApplication;
typedef struct KaonWindow { uint64_t Id; } KaonWindow;
typedef struct KaonDocument { uint64_t Id; } KaonDocument;
typedef struct KaonNode { KaonDocument Document; uint64_t Id; } KaonNode;
/* Element.Node is the same handle, with no allocation or ownership transfer. */
typedef struct KaonElement { KaonNode Node; } KaonElement;

typedef enum KaonNodeType {
    KaonNodeType_Invalid = 0,
    KaonNodeType_Element = 1,
    KaonNodeType_Text = 3
} KaonNodeType;

typedef enum KaonResult {
    KaonOk = 0,
    KaonInvalidHandle,
    KaonInvalidArgument,
    KaonInvalidState,
    KaonError,
    KaonInvalidNodeType
} KaonResult;

/* One application per UI thread. Run once per process. Run opens all its
 * windows and blocks until the last closes. Destroy the application after
 * Run or before starting it to release all remaining windows and documents. */
KaonApplication KaonApplication_Create(void);
KaonResult KaonApplication_Run(KaonApplication app);
/* Request that all windows close after the current callback returns.
 * Repeated requests during Run are harmless. Outside Run this returns
 * KaonInvalidState. Run returns KaonOk on normal shutdown; the caller
 * still owns the application and the process continues. */
KaonResult KaonApplication_Quit(KaonApplication app);
KaonResult KaonApplication_Destroy(KaonApplication app);

/* Create and destroy windows before Run. Closing a running window releases
 * its document and every node, including detached subtrees. */
KaonWindow KaonWindow_Create(KaonApplication app, const char *title, const char *html);
KaonDocument KaonWindow_GetDocument(KaonWindow window);
KaonResult KaonWindow_Destroy(KaonWindow window);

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

/* Remove detaches without destroying. AppendChild moves an existing subtree
 * under an element in the same document. Destroy invalidates every handle
 * in the subtree. */
KaonResult KaonNode_Remove(KaonNode node);
KaonResult KaonNode_AppendChild(KaonNode parent, KaonNode child);
KaonResult KaonNode_Destroy(KaonNode node);

/* The closest registered ancestor (including the target) receives the click.
 * Pass NULL to clear. Keep user alive until cleared, replaced or destroyed.
 * Do not throw exceptions across the callback boundary. */
typedef void (*KaonClickFn)(KaonNode node, void *user);
KaonResult KaonNode_SetOnClick(KaonNode node, KaonClickFn onClick, void *user);

#ifdef __cplusplus
}
#endif
#endif

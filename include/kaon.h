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

typedef enum KaonResult {
    KaonOk = 0,
    KaonInvalidHandle,
    KaonInvalidArgument,
    KaonInvalidState,
    KaonError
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

KaonNode KaonDocument_GetElementById(KaonDocument document, const char *id);
int KaonNode_IsValid(KaonNode node);
/* Both setters replace the children with plain text. SetTextN reads exactly
 * length bytes without a terminator. Embedded NULs and invalid UTF-8 are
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

/* Remove detaches without destroying. AppendChild moves an existing subtree
 * within the same document. Destroy invalidates every handle in the subtree. */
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

#ifndef KAON_H
#define KAON_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct KaonDocument KaonDocument;

/* Strings are NUL-terminated UTF-8. A click reports the nearest element with
 * a nonempty id, starting at the target. Both doc and id are borrowed only
 * for this call. Do not throw exceptions across the callback boundary. */
typedef void (*KaonClickFn)(KaonDocument *doc, const char *id, void *user);

/* Call once on the main thread. Blocks until the window closes.
 * onClick can be NULL. Keep user alive until Kaon_Run returns.
 * Returns zero on success and nonzero on failure. */
int Kaon_Run(const char *title, const char *html, KaonClickFn onClick, void *user);

/* Replace the element's children with plain text. Call from the callback
 * on the UI thread. Returns zero on success and nonzero on failure. */
int KaonDocument_SetText(KaonDocument *doc, const char *id, const char *text);

#ifdef __cplusplus
}
#endif
#endif

#ifndef KAON_H
#define KAON_H

#ifdef __cplusplus
extern "C" {
#endif

typedef struct kaon_document kaon_document;

/* Strings are NUL-terminated UTF-8. A click reports the nearest element with
 * a nonempty id, starting at the target. Both doc and id are borrowed only
 * for this call. Do not throw exceptions across the callback boundary. */
typedef void (*kaon_click_fn)(kaon_document *doc, const char *id, void *user);

/* Call once on the main thread. Blocks until the window closes.
 * on_click can be NULL. Keep user alive until kaon_run returns.
 * Returns zero on success and nonzero on failure. */
int kaon_run(const char *title, const char *html, kaon_click_fn on_click, void *user);

/* Replace the element's children with plain text. Call from the callback
 * on the UI thread. Returns zero on success and nonzero on failure. */
int kaon_set_text(kaon_document *doc, const char *id, const char *text);

#ifdef __cplusplus
}
#endif
#endif

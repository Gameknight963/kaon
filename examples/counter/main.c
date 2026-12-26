#include <kaon.h>
#include <stdio.h>
#include <string.h>

static void OnClick(KaonDocument *doc, const char *id, void *user) {
    if (strcmp(id, "increment") != 0) return;

    unsigned *count = user;
    char value[32];
    snprintf(value, sizeof value, "%u", ++*count);
    if (KaonDocument_SetText(doc, "value", value) != 0)
        fputs("Could not update the counter\n", stderr);
}

int main(void) {
    unsigned count = 0;
    const char *html =
        "<!doctype html><style>"
        "body { margin: 0; height: 100vh; display: flex; flex-direction: column;"
        " align-items: center; justify-content: center; background: #151923;"
        " color: #f5f6ff; font-family: sans-serif; }"
        "#value { font-size: 84px; margin-bottom: 20px; }"
        "button { font-size: 18px; padding: 12px 32px; border: none;"
        " border-radius: 8px; background: #9affe0; color: #10251f; }"
        "button:hover { background: #ccffee; }"
        "</style><div id='value'>0</div><button id='increment'>Add one</button>";
    return Kaon_Run("Kaon Counter", html, OnClick, &count);
}

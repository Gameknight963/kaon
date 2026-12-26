#include <kaon.h>
#include <stdio.h>

typedef struct Counter {
    KaonNode Value;
    unsigned Count;
} Counter;

static void OnClick(KaonNode button, void *user) {
    (void)button;
    Counter *counter = user;
    char value[32];
    snprintf(value, sizeof value, "%u", ++counter->Count);
    if (KaonNode_SetText(counter->Value, value) != KaonOk)
        fputs("Could not update the counter\n", stderr);
}

int main(void) {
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
    KaonApplication app = KaonApplication_Create();
    KaonWindow window = KaonWindow_Create(app, "Kaon Counter", html);
    KaonDocument doc = KaonWindow_GetDocument(window);
    KaonNode button = KaonDocument_GetElementById(doc, "increment");
    Counter counter = {KaonDocument_GetElementById(doc, "value"), 0};

    KaonResult result = KaonNode_SetOnClick(button, OnClick, &counter);
    if (result == KaonOk && KaonNode_IsValid(counter.Value))
        result = KaonApplication_Run(app);
    else
        result = KaonError;
    KaonApplication_Destroy(app);
    return result;
}

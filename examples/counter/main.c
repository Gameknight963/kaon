#include <kaon.h>
#include <stdio.h>

typedef struct Counter {
    KaonNode Value;
    unsigned Count;
} Counter;

static void OnClick(KaonEvent *event, void *user) {
    (void)event;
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
        "</style>";
    KaonApplication app = KaonApplication_Create();
    KaonWindow window = KaonWindow_Create(app, "Kaon Counter", html);
    KaonDocument doc = KaonWindow_GetDocument(window);
    KaonElement body = KaonDocument_GetBody(doc);
    KaonElement value = KaonDocument_CreateElement(doc, "div");
    KaonElement button = KaonDocument_CreateElement(doc, "button");
    KaonNode label = KaonDocument_CreateTextNode(doc, "Add one");
    Counter counter = {KaonDocument_CreateTextNode(doc, "0"), 0};

    KaonResult result = KaonError;
    if (KaonElement_SetAttribute(value, "id", "value") == KaonOk &&
        KaonNode_AppendChild(value, counter.Value) == KaonOk &&
        KaonNode_AppendChild(button, label) == KaonOk &&
        KaonNode_AppendChild(body, value) == KaonOk &&
        KaonNode_AppendChild(body, button) == KaonOk &&
        KaonNode_AddEventListener(button, KAON_EVENT_CLICK, OnClick, &counter).Id)
        result = KaonApplication_RunWithMainWindow(app, window);
    KaonApplication_Destroy(app);
    return result;
}

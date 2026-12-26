#include <kaon.h>
#include <cstdio>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

int main() {
    const char *html = "<div id='parent'><button id='child'><span id='label'>0</span></button></div>";
    auto app = KaonApplication_Create();
    CHECK(KaonApplication_Quit(app) == KaonInvalidState);
    auto first = KaonWindow_Create(app, "First", html);
    auto second = KaonWindow_Create(app, "Second", html);
    auto doc = KaonWindow_GetDocument(first);
    auto other = KaonWindow_GetDocument(second);
    auto parent = KaonDocument_GetElementById(doc, "parent").Node;
    auto child = KaonDocument_GetElementById(doc, "child").Node;
    auto copy = child;
    auto label = KaonDocument_GetElementById(doc, "label").Node;
    auto sibling = KaonDocument_GetElementById(other, "child").Node;
    CHECK(KaonNode_IsValid(label));
    CHECK(!KaonNode_IsValid(KaonDocument_GetElementById(doc, "missing").Node));
    CHECK(KaonNode_AppendChild(parent, sibling) == KaonInvalidArgument);
    CHECK(KaonNode_AppendChild(label, parent) == KaonInvalidArgument);
    CHECK(KaonNode_Remove(child) == KaonOk);
    CHECK(KaonNode_IsValid(label));
    CHECK(!KaonNode_IsValid(KaonDocument_GetElementById(doc, "child").Node));
    CHECK(KaonNode_SetText(label, "detached") == KaonOk);
    CHECK(KaonNode_AppendChild(parent, copy) == KaonOk);
    CHECK(KaonDocument_GetElementById(doc, "child").Node.Id == child.Id);
    CHECK(KaonNode_Destroy(child) == KaonOk);
    CHECK(KaonNode_SetText(parent, "replaced") == KaonOk);
    CHECK(!KaonNode_IsValid(label));
    CHECK(KaonNode_Destroy(copy) == KaonInvalidHandle);
    CHECK(KaonNode_Remove(parent) == KaonOk);
    CHECK(KaonWindow_Destroy(first) == KaonOk);
    CHECK(!KaonNode_IsValid(parent));
    CHECK(KaonWindow_Destroy(first) == KaonInvalidHandle);
    CHECK(KaonNode_IsValid(sibling));
    CHECK(KaonApplication_Destroy(app) == KaonOk);
    CHECK(KaonApplication_Quit(app) == KaonInvalidHandle);
    auto next = KaonApplication_Create();
    auto replacement = KaonWindow_Create(next, "Replacement", html);
    CHECK(KaonWindow_GetDocument(replacement).Id != 0);
    CHECK(KaonApplication_Destroy(app) == KaonInvalidHandle);
    CHECK(KaonNode_SetText(sibling, "stale") == KaonInvalidHandle);
    CHECK(KaonApplication_Destroy(next) == KaonOk);
}

#include <kaon.h>
#include <cstdio>
#include <cstring>
#include <type_traits>

static_assert(std::is_same<KaonElement, KaonNode>::value, "Elements use node handles");

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

int main() {
    auto app = KaonApplication_Create();
    auto window = KaonWindow_Create(app, "Elements", "<!doctype html><style>body { margin: 0 }</style>");
    auto doc = KaonWindow_GetDocument(window);
    auto root = KaonDocument_GetDocumentElement(doc);
    auto body = KaonDocument_GetBody(doc);
    CHECK(KaonNode_GetParent(body).Id == root.Id);
    CHECK(!KaonNode_IsValid(KaonNode_GetParent(root)));
    auto button = KaonDocument_CreateElement(doc, "BUTTON");
    auto text = KaonDocument_CreateTextNode(doc, "Add one");
    CHECK(KaonNode_GetType(button) == KaonNodeType_Element);
    CHECK(KaonNode_GetType(text) == KaonNodeType_Text);
    CHECK(KaonNode_AsElement(button).Id == button.Id);
    CHECK(!KaonNode_IsValid(KaonNode_AsElement(text)));
    CHECK(KaonNode_AppendChild(text, button) == KaonInvalidNodeType);
    CHECK(KaonElement_SetAttribute(text, "id", "x") == KaonInvalidNodeType);
    CHECK(KaonElement_GetTagName(text, nullptr, 0) == SIZE_MAX);
    CHECK(!KaonNode_IsValid(KaonElement_QuerySelector(text, "*")));
    CHECK(!KaonNode_IsValid(KaonDocument_CreateElement(doc, "bad tag")));
    CHECK(KaonNode_AppendChild(button, text) == KaonOk);
    CHECK(KaonNode_GetParent(text).Id == button.Id);
    CHECK(KaonElement_SetAttribute(button, "ID", "add") == KaonOk);
    CHECK(KaonElement_SetAttribute(button, "class", "primary") == KaonOk);
    CHECK(!KaonNode_IsValid(KaonDocument_GetElementById(doc, "add")));
    CHECK(KaonNode_AppendChild(body, button) == KaonOk);
    CHECK(KaonDocument_GetElementById(doc, "add").Id == button.Id);
    CHECK(KaonDocument_QuerySelector(doc, "body > button.primary").Id == button.Id);
    CHECK(KaonElement_QuerySelector(body, "#add").Id == button.Id);
    CHECK(!KaonNode_IsValid(KaonElement_QuerySelector(button, "#add")));
    CHECK(!KaonNode_IsValid(KaonDocument_QuerySelector(doc, "[")));
    char buf[16];
    CHECK(KaonElement_GetTagName(button, buf, sizeof buf) == 6);
    CHECK(std::strcmp(buf, "button") == 0);
    auto tag = KaonElement_GetTagNameAlloc(button);
    CHECK(tag && std::strcmp(tag, "button") == 0);
    Kaon_Free(tag);
    CHECK(KaonElement_GetAttribute(button, "id", buf, sizeof buf) == 3);
    CHECK(std::strcmp(buf, "add") == 0);
    auto attr = KaonElement_GetAttributeAlloc(button, "CLASS");
    CHECK(attr && std::strcmp(attr, "primary") == 0);
    Kaon_Free(attr);
    CHECK(KaonElement_SetAttribute(button, "class", "") == KaonOk);
    CHECK(KaonElement_HasAttribute(button, "class"));
    CHECK(KaonElement_GetAttribute(button, "class", nullptr, 0) == 0);
    CHECK(KaonElement_RemoveAttribute(button, "class") == KaonOk);
    CHECK(!KaonElement_HasAttribute(button, "class"));
    CHECK(KaonElement_GetAttribute(button, "class", buf, sizeof buf) == SIZE_MAX);
    CHECK(buf[0] == 0 && !KaonElement_GetAttributeAlloc(button, "class"));
    CHECK(KaonNode_SetTextN(text, "change", 3) == KaonOk);
    CHECK(KaonNode_GetText(text, buf, sizeof buf) == 3 && std::strcmp(buf, "cha") == 0);
    CHECK(KaonNode_GetText(button, buf, sizeof buf) == 3 && std::strcmp(buf, "cha") == 0);
    CHECK(KaonNode_SetText(button, "reset") == KaonOk);
    CHECK(KaonNode_GetType(text) == KaonNodeType_Text);
    CHECK(!KaonNode_GetParent(text).Id);
    CHECK(KaonNode_Destroy(button) == KaonOk);
    CHECK(KaonElement_RemoveAttribute(button, "id") == KaonInvalidHandle);
    CHECK(!KaonNode_IsValid(KaonNode_AsElement(button)));
    CHECK(KaonApplication_Destroy(app) == KaonOk);
}

#include <kaon.h>
#include <stdio.h>
#include <string.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

int main(void) {
    KaonApplication app = KaonApplication_Create();
    KaonWindow window = KaonWindow_Create(app, "Tree", "<body><main>1<b>2</b>3</main></body>");
    KaonDocument document = KaonWindow_GetDocument(window);
    KaonElement root = KaonDocument_QuerySelector(document, "main");
    KaonElement bold = KaonElement_GetChild(root, 0);
    KaonNode first = KaonNode_GetFirstChild(root);
    KaonNode last = KaonNode_GetLastChild(root);
    CHECK(KaonNode_GetChildNodeCount(root) == 3);
    CHECK(KaonElement_GetChildElementCount(root) == 1);
    CHECK(KaonNode_GetNextSibling(first).Id == bold.Id);
    CHECK(KaonNode_GetPreviousElementSibling(last).Id == bold.Id);
    CHECK(KaonNode_IsConnected(first));
    CHECK(KaonElement_SetStyleProperty(bold, "display", "flex", 0) == KaonOk);
    char *style = KaonElement_GetComputedStyleAlloc(bold, "display");
    CHECK(style && strcmp(style, "flex") == 0);
    Kaon_Free(style);
    KaonNode copy = KaonNode_CloneNode(bold, 1);
    CHECK(KaonNode_Contains(copy, KaonNode_GetFirstChild(copy)));
    CHECK(!KaonNode_IsConnected(copy));
    CHECK(KaonNode_ReplaceChild(root, copy, bold) == KaonOk);
    CHECK(!KaonNode_IsConnected(bold) && KaonNode_IsValid(bold));
    KaonNode invalid[] = {bold, root};
    CHECK(KaonNode_ReplaceChildren(root, invalid, 2) == KaonInvalidArgument);
    CHECK(KaonNode_GetChildNode(root, 1).Id == copy.Id);
    KaonNode nodes[] = {bold, first, bold};
    CHECK(KaonNode_ReplaceChildren(root, nodes, 3) == KaonOk);
    CHECK(KaonNode_GetChildNodeCount(root) == 2 && KaonNode_GetLastChild(root).Id == bold.Id);
    CHECK(KaonElement_SetInnerHtml(root, "<em>new</em>") == KaonOk);
    CHECK(!KaonNode_IsConnected(first) && KaonNode_IsValid(first));
    char *html = KaonElement_GetInnerHtmlAlloc(root);
    CHECK(html && strcmp(html, "<em>new</em>") == 0);
    Kaon_Free(html);
    CHECK(KaonApplication_Destroy(app) == KaonOk);
    return 0;
}

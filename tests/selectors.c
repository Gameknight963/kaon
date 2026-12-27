#include <kaon.h>
#include <stdio.h>
#include <string.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

int main(void) {
    KaonApplication app = KaonApplication_Create();
    KaonWindow window = KaonWindow_Create(app, "Selectors",
        "<!doctype html><ul><li id='first'><input></li><li id='last'></li></ul><ol><li></li></ol>");
    KaonDocument document = KaonWindow_GetDocument(window);
    KaonElement list = KaonDocument_QuerySelector(document, "ul");
    KaonElement first = KaonDocument_GetElementById(document, "first");
    KaonElement last = KaonDocument_GetElementById(document, "last");
    KaonNode text = KaonDocument_CreateTextNode(document, "");
    CHECK(KaonElement_Matches(first, "ul > li:first-child"));
    CHECK(!KaonElement_Matches(last, "["));
    CHECK(KaonElement_Closest(first, "ul, li").Id == first.Id);
    CHECK(KaonElement_Closest(first, "ul").Id == list.Id);
    CHECK(KaonElement_Closest(first, "ol").Id == 0);
    CHECK(!KaonElement_Matches(text, "*") && !KaonElement_Closest(text, "*").Id);

    KaonElement buffer[2] = {0};
    CHECK(KaonDocument_QuerySelectorAll(document, "li", NULL, 0) == 3);
    CHECK(KaonDocument_QuerySelectorAll(document, "li", buffer, 1) == 3);
    CHECK(buffer[0].Id == first.Id && !buffer[1].Id);
    CHECK(KaonElement_QuerySelectorAll(list, "ul, li", buffer, 2) == 2);
    CHECK(buffer[0].Id == first.Id && buffer[1].Id == last.Id);
    CHECK(KaonElement_QuerySelectorAll(list, "[", NULL, 0) == 0);
    CHECK(KaonElement_QuerySelectorAll(list, NULL, buffer, 2) == SIZE_MAX);
    CHECK(KaonDocument_QuerySelectorAll(document, "li", NULL, 1) == SIZE_MAX);
    CHECK(KaonDocument_QuerySelectorAll(document, "\xff", NULL, 0) == SIZE_MAX);
    CHECK(KaonDocument_QuerySelectorAllAlloc(document, "li", NULL) == SIZE_MAX);
    KaonElement *matches = buffer;
    CHECK(KaonElement_QuerySelectorAllAlloc(text, "*", &matches) == SIZE_MAX && !matches);
    matches = buffer;
    CHECK(KaonDocument_QuerySelectorAllAlloc(document, ".absent", &matches) == 0 && !matches);
    CHECK(KaonElement_QuerySelectorAllAlloc(list, "li", &matches) == 2);
    CHECK(matches && matches[0].Id == first.Id && matches[1].Id == last.Id);
    Kaon_Free(matches);

    CHECK(KaonClassList_Remove(first, "item") == KaonOk);
    CHECK(!KaonElement_HasAttribute(first, "class"));
    CHECK(KaonClassList_Add(first, "item") == KaonOk);
    CHECK(KaonClassList_Add(first, "item") == KaonOk);
    CHECK(KaonClassList_Contains(first, "item") && !KaonClassList_Contains(first, "Item"));
    CHECK(KaonClassList_Add(text, "item") == KaonInvalidNodeType);
    CHECK(KaonClassList_Add(first, "") == KaonInvalidArgument);
    CHECK(KaonClassList_Remove(first, NULL) == KaonInvalidArgument);
    CHECK(KaonClassList_Add(first, "\xff") == KaonInvalidArgument);
    int present = -1;
    CHECK(KaonClassList_Toggle(first, "a\tb", &present) == KaonInvalidArgument && present == -1);
    CHECK(KaonClassList_Toggle(first, "done", &present) == KaonOk && present == 1);
    char classes[32];
    CHECK(KaonElement_GetAttribute(first, "class", classes, sizeof classes) == 9);
    CHECK(!strcmp(classes, "item done"));
    CHECK(KaonDocument_QuerySelectorAllAlloc(document, ".done", &matches) == 1);
    CHECK(KaonClassList_Toggle(first, "done", &present) == KaonOk && present == 0);
    CHECK(KaonClassList_Toggle(first, "item", NULL) == KaonOk);
    CHECK(!KaonElement_Matches(first, ".item, .done"));
    CHECK(KaonNode_Destroy(list) == KaonOk);
    CHECK(KaonClassList_Add(first, "item") == KaonInvalidHandle);
    CHECK(KaonElement_QuerySelectorAll(list, "*", NULL, 0) == SIZE_MAX);
    CHECK(KaonApplication_Destroy(app) == KaonOk);
    CHECK(matches && matches[0].Id == first.Id);
    Kaon_Free(matches);
    return 0;
}

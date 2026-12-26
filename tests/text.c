#include <kaon.h>
#include <stdio.h>
#include <string.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

int main(void) {
    KaonApplication app = KaonApplication_Create();
    KaonWindow window = KaonWindow_Create(app, "Text", "<div id='n'>A<b>B</b>C</div>");
    KaonNode node = KaonDocument_GetElementById(KaonWindow_GetDocument(window), "n").Node;
    char buffer[8];
    CHECK(KaonNode_GetText(node, buffer, sizeof buffer) == 3);
    CHECK(strcmp(buffer, "ABC") == 0);

    /* Explicit byte count, no NUL. The euro sign occupies bytes 1..3. */
    const char input[] = {'a', '\xE2', '\x82', '\xAC', 'b'};
    CHECK(KaonNode_SetTextN(node, input, sizeof input) == KaonOk);
    CHECK(KaonNode_GetText(node, NULL, 0) == 5);
    CHECK(KaonNode_GetText(node, NULL, 1) == SIZE_MAX);
    const size_t written[] = {0, 0, 1, 1, 1, 4, 5, 5};
    for (size_t cap = 0; cap < sizeof buffer; ++cap) {
        memset(buffer, '!', sizeof buffer);
        CHECK(KaonNode_GetText(node, buffer, cap) == 5);
        CHECK(buffer[cap] == '!');
        if (cap) {
            CHECK(memcmp(buffer, input, written[cap]) == 0);
            CHECK(buffer[written[cap]] == '\0');
        }
    }
    CHECK(KaonNode_SetTextN(node, NULL, 1) == KaonInvalidArgument);
    CHECK(KaonNode_SetTextN(node, "a\0b", 3) == KaonInvalidArgument);
    CHECK(KaonNode_SetTextN(node, input, 2) == KaonInvalidArgument);
    CHECK(KaonNode_SetText(node, "\xFF") == KaonInvalidArgument);
    char *copy = KaonNode_GetTextAlloc(node);
    CHECK(copy && strcmp(copy, "a\xE2\x82\xAC" "b") == 0);

    CHECK(KaonNode_SetTextN(node, NULL, 0) == KaonOk);
    CHECK(KaonNode_GetText(node, buffer, sizeof buffer) == 0);
    CHECK(buffer[0] == '\0');
    char *empty = KaonNode_GetTextAlloc(node);
    CHECK(empty && empty[0] == '\0');
    Kaon_Free(empty);
    Kaon_Free(NULL);
    CHECK(KaonNode_SetText(node, "new") == KaonOk);
    CHECK(KaonNode_GetText(node, buffer, sizeof buffer) == 3);
    CHECK(strcmp(buffer, "new") == 0);
    CHECK(KaonApplication_Destroy(app) == KaonOk);
    CHECK(KaonNode_GetText(node, buffer, sizeof buffer) == SIZE_MAX);
    CHECK(buffer[0] == '\0');
    CHECK(KaonNode_GetTextAlloc(node) == NULL);
    CHECK(strcmp(copy, "a\xE2\x82\xAC" "b") == 0);
    Kaon_Free(copy);
    return 0;
}

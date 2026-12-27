#include <kaon.h>
#include <cstdio>

#define CHECK(expr) do { if (!(expr)) { \
    std::fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

struct PostedWork {
    int Calls, Releases;
};

static void Invoke(void *user) {
    ++static_cast<PostedWork *>(user)->Calls;
}

static void Release(void *user) {
    ++static_cast<PostedWork *>(user)->Releases;
}

int main() {
    const char *html = "<div id='parent'><button id='child'><span id='label'>0</span></button></div>";
    auto app = KaonApplication_Create();
    PostedWork work = {};
    CHECK(KaonApplication_PostEx(app, nullptr, &work, Release) == KaonInvalidArgument);
    CHECK(KaonApplication_Post(app, Invoke, &work) == KaonOk);
    CHECK(KaonApplication_PostEx(app, Invoke, &work, Release) == KaonOk);
    CHECK(!work.Calls && !work.Releases);
    CHECK(KaonApplication_Quit(app) == KaonInvalidState);
    auto first = KaonWindow_Create(app, "First", html);
    auto second = KaonWindow_Create(app, "Second", html);
    auto doc = KaonWindow_GetDocument(first);
    auto other = KaonWindow_GetDocument(second);
    auto parent = KaonDocument_GetElementById(doc, "parent");
    auto child = KaonDocument_GetElementById(doc, "child");
    auto copy = child;
    auto label = KaonDocument_GetElementById(doc, "label");
    auto sibling = KaonDocument_GetElementById(other, "child");
    CHECK(KaonNode_IsValid(label));
    CHECK(!KaonNode_IsValid(KaonDocument_GetElementById(doc, "missing")));
    CHECK(KaonNode_AppendChild(parent, sibling) == KaonInvalidArgument);
    CHECK(KaonNode_AppendChild(label, parent) == KaonInvalidArgument);
    CHECK(KaonNode_Remove(child) == KaonOk);
    CHECK(KaonNode_IsValid(label));
    CHECK(!KaonNode_IsValid(KaonDocument_GetElementById(doc, "child")));
    CHECK(KaonNode_SetText(label, "detached") == KaonOk);
    CHECK(KaonNode_AppendChild(parent, copy) == KaonOk);
    CHECK(KaonDocument_GetElementById(doc, "child").Id == child.Id);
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
    CHECK(!work.Calls && work.Releases == 1);
    CHECK(KaonApplication_Quit(app) == KaonInvalidHandle);
    auto next = KaonApplication_Create();
    CHECK(KaonApplication_PostEx(app, Invoke, &work, Release) == KaonInvalidHandle);
    CHECK(!work.Calls && work.Releases == 1);
    auto replacement = KaonWindow_Create(next, "Replacement", html);
    CHECK(KaonWindow_GetDocument(replacement).Id != 0);
    CHECK(KaonApplication_Destroy(app) == KaonInvalidHandle);
    CHECK(KaonNode_SetText(sibling, "stale") == KaonInvalidHandle);
    CHECK(KaonApplication_Destroy(next) == KaonOk);
}

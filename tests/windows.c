#include <kaon.h>
#include <stdio.h>
#include <string.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

typedef struct Observer {
    int Cancel;
    int Closed;
    KaonWindow Order[2];
} Observer;

static int OnLifecycle(KaonLifecycleEvent event, KaonWindow window, void *user) {
    Observer *observer = (Observer *)user;
    if (event == KaonLifecycleEvent_Closed && observer->Closed < 2)
        observer->Order[observer->Closed++] = window;
    return event == KaonLifecycleEvent_Closing && observer->Cancel;
}

int main(void) {
    KaonApplication app = KaonApplication_Create();
    Observer observer = {0};
    CHECK(KaonApplication_SetLifecycleHandler(app, OnLifecycle, &observer) == KaonOk);
    KaonWindow owner = KaonWindow_Create(app, "Owner", "");
    KaonWindow child = KaonWindow_Create(app, "Child", "");
    CHECK(KaonApplication_GetWindowCount(app) == 2);
    CHECK(KaonApplication_GetWindow(app, 0).Id == owner.Id);
    CHECK(KaonApplication_GetWindow(app, 1).Id == child.Id);
    CHECK(KaonApplication_GetWindow(app, 2).Id == 0);
    CHECK(KaonWindow_SetOwner(child, owner) == KaonOk);
    CHECK(KaonWindow_GetOwnedWindowCount(owner) == 1);
    CHECK(KaonWindow_GetOwnedWindow(owner, 0).Id == child.Id);
    CHECK(KaonWindow_SetOwner(owner, child) == KaonInvalidArgument);
    uint8_t pixels[] = {15, 42, 33, 255};
    KaonImage icon = KaonImage_FromRgba(pixels, sizeof(pixels), 1, 1);
    CHECK(icon.Id && KaonWindow_SetIcon(child, icon) == KaonOk);
    CHECK(KaonImage_Release(icon) == KaonOk);
    KaonImage retained = KaonWindow_GetIcon(child);
    CHECK(retained.Id && KaonImage_GetWidth(retained) == 1);
    CHECK(KaonImage_CopyRgba(retained, NULL, 0) == sizeof(pixels));
    CHECK(KaonImage_Release(retained) == KaonOk);
    KaonSize requested = {600.5f, 401};
    CHECK(KaonWindow_SetSize(owner, requested) == KaonOk);
    CHECK(KaonWindow_GetSize(owner).Width == requested.Width);
    CHECK(KaonWindow_GetPhysicalSize(owner).Height == 401);
    char title[4];
    CHECK(KaonWindow_GetTitle(owner, title, sizeof(title)) == 5);
    CHECK(strcmp(title, "Own") == 0);
    CHECK(KaonWindow_Show(owner) == KaonOk);
    CHECK(KaonWindow_ShowDialog(child, owner) == KaonOk);
    CHECK(KaonWindow_IsVisible(child));
    observer.Cancel = 1;
    CHECK(KaonWindow_Close(owner) == KaonDefaultPrevented);
    CHECK(!observer.Closed);
    CHECK(KaonWindow_GetOwner(child).Id == owner.Id);
    observer.Cancel = 0;
    CHECK(KaonWindow_Close(owner) == KaonOk);
    CHECK(observer.Closed == 2 && observer.Order[0].Id == child.Id && observer.Order[1].Id == owner.Id);
    CHECK(KaonWindow_Show(owner) == KaonInvalidHandle);
    CHECK(KaonApplication_GetWindowCount(app) == 0);
    CHECK(KaonApplication_Destroy(app) == KaonOk);
    return 0;
}

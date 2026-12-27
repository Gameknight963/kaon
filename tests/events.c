#include <kaon.h>
#include <stdio.h>
#include <string.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

typedef struct Trace {
    KaonNode Parent, Target;
    KaonListener Removed;
    char Order[32];
    unsigned Count;
    int Failed;
} Trace;

static void Record(KaonEvent *event, void *user) {
    Trace *trace = KaonEvent_GetData(event);
    char mark = *(const char *)user;
    if (!trace || trace->Count >= sizeof trace->Order - 1) return;
    trace->Order[trace->Count++] = mark;
    trace->Order[trace->Count] = 0;
    KaonEventPhase phase = KaonEvent_GetPhase(event);
    if (KaonEvent_GetTarget(event).Id != trace->Target.Id ||
        KaonEvent_GetCurrentTarget(event).Id !=
            (phase == KaonEventPhase_Target ? trace->Target.Id : trace->Parent.Id))
        trace->Failed = 1;
    if (mark == 'C' && phase != KaonEventPhase_Capture) trace->Failed = 1;
    if (mark == 'B' && phase != KaonEventPhase_Bubble) trace->Failed = 1;
    if (mark == 'P') {
        KaonEvent_PreventDefault(event);
        if (KaonEvent_DefaultPrevented(event) != KaonEvent_IsCancelable(event))
            trace->Failed = 1;
    }
    if (mark == 'S') KaonEvent_StopPropagation(event);
    if (mark == 'I') KaonEvent_StopImmediatePropagation(event);
    if (mark == 'R') {
        if (KaonNode_RemoveEventListener(trace->Target, trace->Removed) != KaonOk)
            trace->Failed = 1;
        if (!KaonNode_AddEventListener(trace->Target, "edit", Record, "L").Id)
            trace->Failed = 1;
        KaonEventInit nested = {0, 0, trace};
        if (KaonNode_DispatchEvent(trace->Target, "nested", &nested) != KaonOk ||
            strcmp(KaonEvent_GetType(event), "edit") != 0)
            trace->Failed = 1;
    }
}

static void DeleteTarget(KaonEvent *event, void *user) {
    (void)user;
    KaonNode_Destroy(KaonEvent_GetTarget(event));
}

typedef struct Lifetime {
    KaonNode Node;
    KaonListener Listener;
    int Calls, Releases, Active, ReleasedEarly, ValidAtRelease;
} Lifetime;

static void Release(void *user) {
    Lifetime *state = user;
    ++state->Releases;
    state->ReleasedEarly = state->Active;
    state->ValidAtRelease = KaonNode_IsValid(state->Node);
}

static void RemoveNested(KaonEvent *event, void *user) {
    Lifetime *state = user;
    ++state->Active;
    if (++state->Calls == 1)
        KaonNode_DispatchEvent(state->Node, "nested-removal", NULL);
    else
        KaonNode_RemoveEventListener(KaonEvent_GetCurrentTarget(event), state->Listener);
    --state->Active;
}

static int TestCleanup(KaonApplication app) {
    KaonWindow window = KaonWindow_Create(app, "Lifetime", "<div id=p><span id=t>text</span></div>");
    KaonDocument doc = KaonWindow_GetDocument(window);
    KaonNode parent = KaonDocument_GetElementById(doc, "p");
    KaonNode child = KaonDocument_GetElementById(doc, "t");
    Lifetime state = {0};
    state.Node = child;
    CHECK(!KaonNode_AddEventListenerEx(child, "", Record, &state, Release).Id);
    CHECK(!state.Releases);
    state.Listener = KaonNode_AddEventListenerEx(child, "nested-removal", RemoveNested, &state, Release);
    CHECK(KaonNode_DispatchEvent(child, "nested-removal", NULL) == KaonOk);
    CHECK(state.Calls == 2 && state.Releases == 1 && !state.ReleasedEarly && state.ValidAtRelease);
    CHECK(KaonNode_RemoveEventListener(child, state.Listener) == KaonInvalidHandle);
    CHECK(KaonNode_AddCaptureEventListenerEx(child, "edit", Record, &state, Release).Id);
    CHECK(KaonNode_Remove(child) == KaonOk && state.Releases == 1);
    CHECK(KaonNode_AppendChild(parent, child) == KaonOk);
    CHECK(KaonNode_SetText(parent, "new") == KaonOk);
    CHECK(state.Releases == 1 && KaonNode_IsValid(child));
    CHECK(KaonNode_Destroy(child) == KaonOk);
    CHECK(state.Releases == 2 && !state.ValidAtRelease);
    state.Node = parent;
    CHECK(KaonNode_AddEventListenerEx(parent, "edit", Record, &state, Release).Id);
    CHECK(KaonWindow_Destroy(window) == KaonOk);
    CHECK(state.Releases == 3 && !state.ValidAtRelease);
    return 0;
}

int main(void) {
    KaonApplication app = KaonApplication_Create();
    CHECK(TestCleanup(app) == 0);
    KaonWindow window = KaonWindow_Create(app, "Events", "<div id=p><button id=t>Test</button></div>");
    KaonDocument doc = KaonWindow_GetDocument(window);
    KaonNode parent = KaonDocument_GetElementById(doc, "p");
    KaonNode target = KaonDocument_GetElementById(doc, "t");
    Trace trace = {0};
    trace.Parent = parent;
    trace.Target = target;
    KaonEventInit init = {1, 1, &trace};

    CHECK(KaonNode_AddEventListener(parent, "custom", Record, "B").Id);
    CHECK(KaonNode_AddCaptureEventListener(parent, "custom", Record, "C").Id);
    CHECK(KaonNode_AddEventListener(target, "custom", Record, "P").Id);
    CHECK(KaonNode_AddEventListener(target, "custom", Record, "A").Id);
    CHECK(KaonNode_AddCaptureEventListener(target, "custom", Record, "T").Id);
    CHECK(KaonNode_DispatchEvent(target, "Custom", &init) == KaonOk && !trace.Count);
    CHECK(KaonNode_DispatchEvent(target, "custom", &init) == KaonDefaultPrevented);
    CHECK(!strcmp(trace.Order, "CTPAB"));
    trace.Count = 0;
    KaonEventInit local = {0, 0, &trace};
    CHECK(KaonNode_DispatchEvent(target, "custom", &local) == KaonOk);
    CHECK(!strcmp(trace.Order, "CTPA"));

    trace.Count = 0;
    CHECK(KaonNode_AddEventListener(parent, KAON_EVENT_CLICK, Record, "B").Id);
    KaonListener stop = KaonNode_AddEventListener(target, "click", Record, "S");
    CHECK(stop.Id && KaonNode_AddEventListener(target, "click", Record, "A").Id);
    CHECK(KaonNode_DispatchEvent(target, KAON_EVENT_CLICK, &init) == KaonOk);
    CHECK(!strcmp(trace.Order, "SA"));
    CHECK(KaonNode_RemoveEventListener(parent, stop) == KaonInvalidHandle);
    CHECK(KaonNode_RemoveEventListener(target, stop) == KaonOk);
    CHECK(KaonNode_RemoveEventListener(target, stop) == KaonInvalidHandle);
    trace.Count = 0;
    CHECK(KaonNode_AddEventListener(target, "click", Record, "I").Id);
    CHECK(KaonNode_AddEventListener(target, "click", Record, "X").Id);
    CHECK(KaonNode_DispatchEvent(target, "click", &init) == KaonOk);
    CHECK(!strcmp(trace.Order, "AI"));

    trace.Count = 0;
    CHECK(KaonNode_AddEventListener(target, "nested", Record, "N").Id);
    KaonListener change = KaonNode_AddEventListener(target, "edit", Record, "R");
    trace.Removed = KaonNode_AddEventListener(target, "edit", Record, "X");
    CHECK(KaonNode_DispatchEvent(target, "edit", &init) == KaonOk);
    CHECK(!strcmp(trace.Order, "RN"));
    CHECK(KaonNode_RemoveEventListener(target, change) == KaonOk);
    CHECK(KaonNode_DispatchEvent(target, "edit", &init) == KaonOk);
    CHECK(!strcmp(trace.Order, "RNL"));

    CHECK(!KaonNode_AddEventListener(target, "", Record, NULL).Id);
    CHECK(!KaonNode_AddEventListener(target, "invalid", NULL, NULL).Id);
    CHECK(KaonNode_DispatchEvent(target, "no-listeners", NULL) == KaonOk);
    CHECK(KaonNode_DispatchEvent(target, NULL, NULL) == KaonInvalidArgument);
    CHECK(KaonNode_AddEventListener(target, "destroy", DeleteTarget, NULL).Id);
    CHECK(KaonNode_AddEventListener(target, "destroy", Record, "X").Id);
    CHECK(KaonNode_AddEventListener(parent, "destroy", Record, "B").Id);
    CHECK(KaonNode_DispatchEvent(target, "destroy", &init) == KaonOk);
    CHECK(!strcmp(trace.Order, "RNLB") && !trace.Failed);
    CHECK(KaonNode_DispatchEvent(target, "destroy", NULL) == KaonInvalidHandle);
    Lifetime state = {0};
    state.Node = parent;
    CHECK(KaonNode_AddEventListenerEx(parent, "edit", Record, &state, Release).Id);
    CHECK(KaonApplication_Destroy(app) == KaonOk);
    CHECK(state.Releases == 1 && !state.ValidAtRelease);
    return 0;
}

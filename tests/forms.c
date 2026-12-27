#include <kaon.h>
#include <stdio.h>
#include <string.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Check failed at line %d: %s\n", __LINE__, #expr); \
    return 1; \
} } while (0)

static void Cancel(KaonEvent *event, void *user) {
    int *count = user;
    ++*count;
    KaonEvent_PreventDefault(event);
}

int main(void) {
    KaonApplication app = KaonApplication_Create();
    KaonWindow window = KaonWindow_Create(app, "Forms",
        "<form id='form'><input id='title' value='initial'>"
        "<textarea id='bio'>old</textarea><input type='checkbox' id='check' checked>"
        "<select id='list'><option disabled>One</option><option value='two'>Two</option></select>"
        "<button id='button'>Submit</button></form>");
    KaonDocument document = KaonWindow_GetDocument(window);
    KaonElement form = KaonDocument_GetElementById(document, "form");
    KaonElement input = KaonDocument_GetElementById(document, "title");
    KaonElement box = KaonDocument_GetElementById(document, "check");
    KaonElement area = KaonDocument_GetElementById(document, "bio");
    KaonElement list = KaonDocument_GetElementById(document, "list");
    KaonElement button = KaonDocument_GetElementById(document, "button");
    KaonNode text = KaonDocument_CreateTextNode(document, "");
    CHECK(KaonElement_GetKind(text) == KaonElementKind_Invalid);
    CHECK(KaonElement_GetKind(KaonDocument_GetBody(document)) == KaonElementKind_Generic);
    CHECK(KaonElement_GetKind(form) == KaonElementKind_Form);
    CHECK(KaonElement_GetKind(input) == KaonElementKind_Input);
    CHECK(KaonElement_GetKind(area) == KaonElementKind_TextArea);
    CHECK(KaonElement_GetKind(button) == KaonElementKind_Button);
    CHECK(KaonElement_GetKind(list) == KaonElementKind_Select);
    CHECK(KaonFormControl_GetForm(input).Id == form.Id);
    CHECK(KaonElement_Focus(text) == KaonInvalidNodeType);
    CHECK(KaonDocument_GetActiveElement(document).Id == 0);
    CHECK(KaonElement_Focus(input) == KaonOk);
    CHECK(KaonDocument_GetActiveElement(document).Id == input.Id);
    CHECK(KaonElement_Blur(button) == KaonOk);
    CHECK(KaonDocument_GetActiveElement(document).Id == input.Id);

    const char *value = "a\xF0\x9F\x98\x80" "b";
    char buffer[16] = "unchanged";
    CHECK(KaonInputElement_SetValue(input, value) == KaonOk);
    CHECK(KaonInputElement_GetValue(input, NULL, 0) == 6);
    CHECK(KaonInputElement_GetValue(input, NULL, 1) == SIZE_MAX);
    CHECK(KaonInputElement_GetValue(input, buffer, 5) == 6 && !strcmp(buffer, "a"));
    CHECK(KaonInputElement_GetValue(area, buffer, sizeof buffer) == SIZE_MAX && !buffer[0]);
    CHECK(KaonInputElement_GetValueAlloc(area) == NULL);
    CHECK(KaonInputElement_SetValue(input, NULL) == KaonInvalidArgument);
    CHECK(KaonInputElement_SetValue(input, "\xFF") == KaonInvalidArgument);
    CHECK(KaonInputElement_SetValue(area, value) == KaonInvalidNodeType);
    CHECK(KaonInputElement_GetDefaultValue(input, buffer, sizeof buffer) == 7 && !strcmp(buffer, "initial"));
    CHECK(KaonInputElement_SetDefaultValue(input, "new default") == KaonOk);
    char *copy = KaonInputElement_GetValueAlloc(input);
    CHECK(copy && !strcmp(copy, value));

    size_t start, end;
    CHECK(KaonTextControl_SetSelectionRange(input, KaonTextUnit_Utf8, 1, 5) == KaonOk);
    CHECK(KaonTextControl_GetSelection(input, KaonTextUnit_Utf16, &start, &end) == KaonOk);
    CHECK(start == 1 && end == 3);
    CHECK(KaonTextControl_SetSelectionRange(input, KaonTextUnit_Utf16, 1, 2) == KaonInvalidArgument);
    CHECK(KaonTextControl_SetSelectionRange(input, KaonTextUnit_Utf8, 2, 5) == KaonInvalidArgument);
    CHECK(KaonTextControl_GetSelection(input, KaonTextUnit_Utf8, &start, &end) == KaonOk);
    CHECK(start == 1 && end == 5);
    CHECK(KaonTextControl_GetSelection(input, KaonTextUnit_Utf8, NULL, &end) == KaonInvalidArgument);
    CHECK(KaonTextControl_GetSelection(input, (KaonTextUnit)123, &start, &end) == KaonInvalidArgument);
    CHECK(KaonTextControl_SelectAll(box) == KaonInvalidNodeType);
    CHECK(KaonTextControl_SelectAll(input) == KaonOk);
    CHECK(KaonTextControl_GetSelection(input, KaonTextUnit_Utf8, &start, &end) == KaonOk);
    CHECK(start == 0 && end == 6);

    int flag;
    CHECK(KaonFormControl_SetDisabled(input, 1) == KaonOk);
    CHECK(KaonFormControl_GetDisabled(input, &flag) == KaonOk && flag);
    CHECK(KaonDocument_GetActiveElement(document).Id == 0);
    CHECK(KaonTextControl_SetReadOnly(area, 1) == KaonOk);
    CHECK(KaonTextControl_GetReadOnly(area, &flag) == KaonOk && flag);
    CHECK(KaonTextAreaElement_SetValue(area, "edited") == KaonOk);
    CHECK(KaonTextAreaElement_SetDefaultValue(area, "new") == KaonOk);
    CHECK(KaonTextAreaElement_GetValue(area, buffer, sizeof buffer) == 6 && !strcmp(buffer, "edited"));
    CHECK(KaonNode_GetText(area, buffer, sizeof buffer) == 3 && !strcmp(buffer, "new"));
    CHECK(KaonInputElement_GetChecked(box, NULL) == KaonInvalidArgument);
    CHECK(KaonInputElement_GetChecked(input, &flag) == KaonInvalidNodeType);
    CHECK(KaonInputElement_SetChecked(button, 1) == KaonInvalidNodeType);
    CHECK(KaonInputElement_GetChecked(box, &flag) == KaonOk && flag);
    CHECK(KaonInputElement_SetChecked(box, 0) == KaonOk);
    CHECK(KaonInputElement_GetDefaultChecked(box, &flag) == KaonOk && flag);

    int index;
    CHECK(KaonSelectElement_GetLength(list, &index) == KaonOk && index == 2);
    CHECK(KaonSelectElement_GetSelectedIndex(list, &index) == KaonOk && index == 1);
    CHECK(KaonSelectElement_GetOption(list, -1).Id == 0);
    KaonElement option = KaonSelectElement_GetOption(list, 1);
    CHECK(KaonElement_GetKind(option) == KaonElementKind_Option);
    CHECK(KaonOptionElement_GetSelected(option, &flag) == KaonOk && flag);
    CHECK(KaonSelectElement_SetValue(list, "missing") == KaonOk);
    CHECK(KaonSelectElement_GetSelectedIndex(list, &index) == KaonOk && index == -1);
    CHECK(KaonSelectElement_SetValue(button, "missing") == KaonInvalidNodeType);

    int count = 0;
    KaonListener listener = KaonNode_AddEventListener(form, KAON_EVENT_RESET, Cancel, &count);
    CHECK(KaonFormElement_Reset(input) == KaonInvalidNodeType);
    CHECK(KaonFormElement_Reset(form) == KaonDefaultPrevented && count == 1);
    CHECK(KaonInputElement_GetChecked(box, &flag) == KaonOk && !flag);
    CHECK(KaonNode_RemoveEventListener(form, listener) == KaonOk);
    CHECK(KaonFormElement_Reset(form) == KaonOk);
    CHECK(KaonInputElement_GetChecked(box, &flag) == KaonOk && flag);
    CHECK(KaonInputElement_GetValue(input, buffer, sizeof buffer) == 11 && !strcmp(buffer, "new default"));
    CHECK(KaonTextAreaElement_GetValue(area, buffer, sizeof buffer) == 3 && !strcmp(buffer, "new"));
    CHECK(KaonSelectElement_GetValue(list, buffer, sizeof buffer) == 3 && !strcmp(buffer, "two"));
    KaonNode_AddEventListener(form, KAON_EVENT_SUBMIT, Cancel, &count);
    CHECK(KaonFormElement_RequestSubmit(form) == KaonDefaultPrevented && count == 2);
    CHECK(KaonFormElement_Submit(form) == KaonOk && count == 2);
    CHECK(KaonNode_Destroy(form) == KaonOk);
    CHECK(KaonInputElement_GetChecked(box, &flag) == KaonInvalidHandle);
    CHECK(KaonInputElement_GetValue(input, buffer, sizeof buffer) == SIZE_MAX && !buffer[0]);
    CHECK(KaonApplication_Destroy(app) == KaonOk);
    CHECK(!strcmp(copy, value));
    Kaon_Free(copy);
    return 0;
}

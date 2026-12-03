// Mail admin interactions (vanilla JS, like every script
// in this app), loaded after admin.js on the mail pages
// only. Jobs: the campaign send confirmation and the
// notification mail editor's tag chips.

// Campaign send confirmation: one form carries both send
// buttons (now / scheduled), a send cannot be taken back,
// and the bare submit event cannot tell the buttons apart —
// so the click confirms first, naming the recipient count
// the confirm page rendered into the form.
document.addEventListener("click", (event) => {
    const button = event.target;
    if (!button || (button.id !== "campaign-send-now" && button.id !== "campaign-send-scheduled")) {
        return;
    }
    const form = button.closest("form");
    const count = form ? form.dataset.recipientCount : "";
    const audience = count ? `メールマガジン購読者 ${count} 名` : "メールマガジン購読者";
    const message = button.id === "campaign-send-now"
        ? `${audience}へ今すぐ配信します。よろしいですか？`
        : `${audience}へ予約配信します。予約を取り消すことはできません。よろしいですか？`;
    if (!window.confirm(message)) {
        event.preventDefault();
    }
});

// Notification mail editor: clicking a tag chip inserts
// the tag at the body textarea's cursor, so operators
// never have to type tag names from memory. The input
// event feeds the form's unsaved-changes guard, like a
// keystroke would.
document.addEventListener("click", (event) => {
    const chip = event.target.closest("[data-tag-insert]");
    if (!chip) {
        return;
    }
    const area = document.querySelector("textarea[name=body]");
    if (!area) {
        return;
    }
    const tag = "{" + chip.getAttribute("data-tag-insert") + "}";
    const start = typeof area.selectionStart === "number" ? area.selectionStart : area.value.length;
    const end = typeof area.selectionEnd === "number" ? area.selectionEnd : area.value.length;
    area.setRangeText(tag, start, end, "end");
    area.focus();
    area.dispatchEvent(new Event("input", { bubbles: true }));
});

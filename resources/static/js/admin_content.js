// Content admin interactions (vanilla JS, like every
// script in this app), loaded after admin.js on the
// content, post, page-template, home-content and menu
// pages only. Jobs: the page builder block editor, the
// content page preview, format toggle and meta counter,
// the top page hero's image picker and live preview, the
// top page pin editors, and the menu editor's add-link
// row.

// Content page preview (CMS spec C-2): the editor's preview
// button shows the UNSAVED title/body in the storefront layout
// in a new tab. It cannot be a second submit button in the
// edit form -- the multiple-click guard would mark the edit
// form as submitting and block the real save -- so the click
// builds a throwaway form carrying the current values (and the
// edit form's hidden fields, the CSRF token among them) and
// submits that instead. The edit form itself is never
// submitted, and no preview URL or token exists to leak.
document.addEventListener("click", (event) => {
    const button = event.target.closest("[data-preview]");
    if (!button) return;
    const form = button.closest("form");
    if (!form) return;
    const title = form.querySelector('input[name="title"]');
    const body = form.querySelector('textarea[name="body_md"]');
    const temp = document.createElement("form");
    temp.method = "post";
    temp.action = button.dataset.preview;
    temp.target = "_blank";
    const add = (name, value) => {
        const input = document.createElement("input");
        input.type = "hidden";
        input.name = name;
        input.value = value;
        temp.append(input);
    };
    form.querySelectorAll('input[type="hidden"]').forEach((input) => {
        add(input.name, input.value);
    });
    add("title", title ? title.value : "");
    add("body_md", body ? body.value : "");
    const format = form.querySelector('input[name="format"]:checked');
    add("format", format ? format.value : "markdown");
    document.body.append(temp);
    temp.submit();
    temp.remove();
});

// Content page format toggle (CMS v2): selecting HTML switches
// the body textarea to a monospace face — code reads as code.
// Presentation only; the server re-reads the format from the
// submitted radio on every save and preview.
document.querySelectorAll('input[name="format"]').forEach((radio) => {
    radio.addEventListener("change", () => {
        const form = radio.closest("form");
        const body = form ? form.querySelector("[data-body-source]") : null;
        if (body) {
            body.classList.toggle(
                "body-source-html",
                radio.checked && radio.value === "html"
            );
        }
    });
});

// Meta description counter (CMS spec C-2): the editor's meta
// field shows its live character count against the limit the
// server enforces. The count is a convenience only; the
// server's validation stays authoritative.
document.querySelectorAll("[data-meta-counter]").forEach((field) => {
    const label = field.closest("label");
    const counter = label ? label.querySelector("[data-meta-count]") : null;
    if (!counter) return;
    const update = () => {
        counter.textContent = "（現在 " + String(field.value).length + " / 160文字）";
    };
    field.addEventListener("input", update);
    update();
});

// Top page hero (CMS C-3): the image list uploads through
// the product image endpoint — the one upload pipeline, so
// the hero obeys the same type/size rules as product
// images — and the preview band mirrors the hero fields as
// they are typed, at desktop or phone width. The list is
// capped at ten (the server refuses more); the hidden
// field carries the paths comma-joined, the pins' contract.
(() => {
    const field = document.querySelector("[data-hero-images-field]");
    if (!field) {
        return;
    }
    const form = field.closest("form");
    const box = document.querySelector("[data-hero-images]");
    const rowsBox = box.querySelector("[data-hero-image-rows]");
    const fileInput = box.querySelector("[data-hero-image-file]");
    const addLabel = fileInput ? fileInput.closest("label") : null;
    const status = box.querySelector("[data-hero-image-status]");
    const errorBox = box.querySelector("[data-hero-image-error]");
    const previewImg = document.querySelector("[data-hero-preview-img]");
    const previewHeadline = document.querySelector("[data-hero-preview-headline]");
    const previewText = document.querySelector("[data-hero-preview-text]");
    const previewStage = document.querySelector("[data-hero-preview-stage]");
    const previewPlain = document.querySelector("[data-hero-preview-plain]");
    const previewHeadlinePlain = document.querySelector(
        "[data-hero-preview-headline-plain]"
    );
    const previewTextPlain = document.querySelector(
        "[data-hero-preview-text-plain]"
    );
    const linksField = document.querySelector("[data-hero-image-links-field]");
    const previewFrame = document.querySelector("[data-hero-preview-frame]");
    const MAX_IMAGES = 10;

    const rows = () =>
        Array.from(rowsBox.querySelectorAll("[data-hero-image-row]"));

    const sync = (announce) => {
        const paths = rows().map((row) => row.dataset.heroImagePath);
        field.value = paths.join(",");
        if (linksField) {
            linksField.value = rows()
                .map((row) => {
                    const input = row.querySelector("[data-hero-image-link]");
                    return input ? input.value.trim() : "";
                })
                .join(",");
        }
        if (announce) {
            // A programmatic set fires no event; announce it
            // so change listeners (the unsaved-changes guard)
            // see it.
            field.dispatchEvent(new Event("input", { bubbles: true }));
            if (linksField) {
                linksField.dispatchEvent(new Event("input", { bubbles: true }));
            }
        }
        if (addLabel) {
            addLabel.hidden = paths.length >= MAX_IMAGES;
        }
        if (previewImg) {
            if (paths.length) {
                previewImg.src = paths[0];
                previewImg.hidden = false;
            } else {
                previewImg.hidden = true;
                previewImg.removeAttribute("src");
            }
        }
        if (previewStage) {
            previewStage.hidden = paths.length === 0;
        }
        if (previewPlain) {
            previewPlain.hidden = paths.length !== 0;
        }
    };

    const buildRow = (path, link) => {
        const row = document.createElement("li");
        row.className = "pin-row";
        row.dataset.heroImageRow = "";
        row.dataset.heroImagePath = path;
        const wrap = document.createElement("div");
        const main = document.createElement("div");
        main.className = "hero-image-main";
        const img = document.createElement("img");
        img.className = "hero-image-thumb";
        img.src = path;
        img.alt = "";
        const name = document.createElement("span");
        name.className = "pin-name";
        name.textContent = path;
        const actions = document.createElement("span");
        actions.className = "pin-actions";
        const up = document.createElement("button");
        up.type = "button";
        up.className = "secondary-button";
        up.dataset.heroImageUp = "";
        up.setAttribute("aria-label", "上へ");
        up.textContent = "↑";
        const down = document.createElement("button");
        down.type = "button";
        down.className = "secondary-button";
        down.dataset.heroImageDown = "";
        down.setAttribute("aria-label", "下へ");
        down.textContent = "↓";
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "secondary-button";
        remove.dataset.heroImageRemove = "";
        remove.textContent = "外す";
        actions.append(up, down, remove);
        main.append(img, name, actions);
        const linkRow = document.createElement("label");
        linkRow.className = "hero-image-link-row";
        linkRow.textContent = "リンク先 ";
        const linkInput = document.createElement("input");
        linkInput.type = "text";
        linkInput.dataset.heroImageLink = "";
        linkInput.value = link || "";
        linkInput.placeholder = "/special（空欄ならリンクなし）";
        linkRow.append(linkInput);
        wrap.append(main, linkRow);
        row.append(wrap);
        return row;
    };

    rowsBox.addEventListener("input", (event) => {
        if (event.target.closest("[data-hero-image-link]")) {
            sync(true);
        }
    });

    box.addEventListener("click", (event) => {
        const row = event.target.closest("[data-hero-image-row]");
        if (!row) {
            return;
        }
        if (event.target.closest("[data-hero-image-remove]")) {
            row.remove();
            sync(true);
        } else if (event.target.closest("[data-hero-image-up]")) {
            const prev = row.previousElementSibling;
            if (prev) {
                rowsBox.insertBefore(row, prev);
                sync(true);
            }
        } else if (event.target.closest("[data-hero-image-down]")) {
            const next = row.nextElementSibling;
            if (next) {
                rowsBox.insertBefore(next, row);
                sync(true);
            }
        }
    });

    if (fileInput) {
        fileInput.addEventListener("change", async () => {
            const file = fileInput.files && fileInput.files[0];
            if (!file) {
                return;
            }
            if (errorBox) {
                errorBox.hidden = true;
            }
            if (status) {
                status.hidden = false;
            }
            try {
                const tokenInput = form.querySelector('input[name="csrf_token"]');
                const body = new FormData();
                body.append("image", file);
                const response = await fetch("/admin/products/image-upload", {
                    method: "POST",
                    headers: { "x-csrf-token": tokenInput ? tokenInput.value : "" },
                    body,
                });
                const data = await response.json().catch(() => null);
                if (!response.ok || !data || !data.url) {
                    throw new Error(
                        (data && (data.message || data.error)) ||
                            "アップロードに失敗しました。"
                    );
                }
                if (rows().some((row) => row.dataset.heroImagePath === data.url)) {
                    throw new Error("その画像は既に追加されています。");
                }
                rowsBox.append(buildRow(data.url));
                sync(true);
            } catch (error) {
                if (errorBox) {
                    errorBox.textContent =
                        error.message || "アップロードに失敗しました。";
                    errorBox.hidden = false;
                }
            } finally {
                if (status) {
                    status.hidden = true;
                }
                fileInput.value = "";
            }
        });
    }

    const bindPreview = (name, target) => {
        const input = form.querySelector('input[name="' + name + '"]');
        if (!input || !target) {
            return;
        }
        input.addEventListener("input", () => {
            target.textContent = input.value;
        });
    };
    bindPreview("hero_headline", previewHeadline);
    bindPreview("hero_text", previewText);
    bindPreview("hero_headline", previewHeadlinePlain);
    bindPreview("hero_text", previewTextPlain);

    document.querySelectorAll("[data-hero-preview-width]").forEach((button) => {
        button.addEventListener("click", () => {
            document
                .querySelectorAll("[data-hero-preview-width]")
                .forEach((other) => other.classList.remove("is-active"));
            button.classList.add("is-active");
            if (previewFrame) {
                previewFrame.classList.toggle(
                    "is-sp",
                    button.dataset.heroPreviewWidth === "sp"
                );
            }
        });
    });

    sync(false);
})();

// Menu editor add-link: the server renders one blank row per
// menu (the no-script fallback); this button clones the blank
// row template with the next free field index, under the
// exact field-name contract the save already parses. A cloned
// row can be removed again before saving; a row left empty is
// ignored by the save either way.
(() => {
    document.querySelectorAll("[data-menu-add]").forEach((button) => {
        const menu = button.getAttribute("data-menu-add");
        const form = button.closest("form");
        if (!form) return;
        const container = form.querySelector(`[data-menu-blank-rows="${menu}"]`);
        const template = form.querySelector(`[data-menu-blank-template="${menu}"]`);
        if (!container || !template) return;
        button.addEventListener("click", () => {
            let maxIndex = -1;
            let rowCount = 0;
            form.querySelectorAll(`input[name^="items[${menu}]["]`).forEach((input) => {
                const match = input.name.match(/\[(\d+)\]/);
                if (match) maxIndex = Math.max(maxIndex, Number(match[1]));
                if (input.name.endsWith("[label]")) rowCount += 1;
            });
            const holder = document.createElement("div");
            holder.innerHTML = template.innerHTML
                .replaceAll("__INDEX__", String(maxIndex + 1))
                .replaceAll("__SORT__", String((rowCount + 1) * 10));
            const row = holder.firstElementChild;
            if (!row) return;
            container.appendChild(row);
            const first = row.querySelector("input[type=\"text\"]");
            if (first) first.focus();
            // Wake the unsaved-changes guard: a structural
            // change carries no input event of its own.
            form.dispatchEvent(new Event("input", { bubbles: true }));
        });
    });
    document.querySelectorAll("[data-menu-blank-rows]").forEach((container) => {
        container.addEventListener("click", (event) => {
            const remove = event.target.closest("[data-menu-row-remove]");
            if (!remove) return;
            const row = remove.closest("[data-menu-blank-row]");
            if (row) row.remove();
        });
    });
})();

// Top page pin editors: the operator builds each section's
// pin list in the browser — add from the searchable picker,
// reorder, remove — and each mutation rewrites the section's
// one hidden field with the rows' ids, comma-joined in row
// order: that field is the form's pin contract. Every
// mutation also dispatches an
// input event from the list, feeding the form's
// unsaved-changes guard like a keystroke would.
(() => {
    const markDirty = (list) => {
        list.dispatchEvent(new Event("input", { bubbles: true }));
    };
    // Rewrites the section's hidden field from its rows, in
    // row order: the field is the form's only pin contract.
    const syncField = (editor) => {
        const field = editor.querySelector("[data-pin-field]");
        const ids = Array.from(editor.querySelectorAll("[data-pin-row]")).map(
            (row) => row.getAttribute("data-pin-id"),
        );
        field.value = ids.join(",");
    };
    const buildRow = (editor, id, label) => {
        const row = document.createElement("li");
        row.className = "pin-row";
        row.setAttribute("data-pin-row", "");
        row.setAttribute("data-pin-id", id);
        const name = document.createElement("span");
        name.className = "pin-name";
        name.textContent = label;
        const actions = document.createElement("span");
        actions.className = "pin-actions";
        const up = document.createElement("button");
        up.type = "button";
        up.className = "secondary-button";
        up.setAttribute("data-pin-up", "");
        up.setAttribute("aria-label", "上へ");
        up.textContent = "↑";
        const down = document.createElement("button");
        down.type = "button";
        down.className = "secondary-button";
        down.setAttribute("data-pin-down", "");
        down.setAttribute("aria-label", "下へ");
        down.textContent = "↓";
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "secondary-button";
        remove.setAttribute("data-pin-remove", "");
        remove.textContent = "外す";
        actions.append(up, down, remove);
        row.append(name, actions);
        return row;
    };
    document.addEventListener("click", (event) => {
        const add = event.target.closest("[data-pin-add]");
        if (add) {
            const editor = add.closest("[data-pin-editor]");
            const select = editor.querySelector("[data-combobox-select]");
            const list = editor.querySelector("[data-pin-list]");
            const id = select.value;
            if (!id) {
                return;
            }
            const cap = Number(editor.getAttribute("data-pin-cap") || "0");
            const rows = list.querySelectorAll("[data-pin-row]");
            const already = Array.from(rows).some(
                (row) => row.getAttribute("data-pin-id") === id,
            );
            if (already || (cap > 0 && rows.length >= cap)) {
                return;
            }
            const option = select.options[select.selectedIndex];
            list.appendChild(buildRow(editor, id, option ? option.textContent.trim() : id));
            select.value = "";
            select.dispatchEvent(new Event("change", { bubbles: true }));
            syncField(editor);
            markDirty(list);
            return;
        }
        const remove = event.target.closest("[data-pin-remove]");
        if (remove) {
            const row = remove.closest("[data-pin-row]");
            const list = row.closest("[data-pin-list]");
            const editor = row.closest("[data-pin-editor]");
            row.remove();
            syncField(editor);
            markDirty(list);
            return;
        }
        const up = event.target.closest("[data-pin-up]");
        if (up) {
            const row = up.closest("[data-pin-row]");
            const prev = row.previousElementSibling;
            if (prev) {
                row.parentElement.insertBefore(row, prev);
                syncField(row.closest("[data-pin-editor]"));
                markDirty(row.closest("[data-pin-list]"));
            }
            return;
        }
        const down = event.target.closest("[data-pin-down]");
        if (down) {
            const row = down.closest("[data-pin-row]");
            const next = row.nextElementSibling;
            if (next) {
                row.parentElement.insertBefore(next, row);
                syncField(row.closest("[data-pin-editor]"));
                markDirty(row.closest("[data-pin-list]"));
            }
        }
    });
})();

// Page builder block editor (CMS_SPEC §10): the shared
// editor on the content-page and blog-post forms. The
// server renders one fieldset per block (plus hidden
// templates); this module clones, reorders (buttons and
// drag), duplicates and removes fieldsets and serialises
// the list into the form's hidden `blocks` field on every
// change. The server re-validates the JSON at save — this
// is a convenience, never the authority.
//
// The rail is Shopify-style: a list of compact rows, one
// block's drill-in settings, or the add-block picker —
// three views over the SAME fieldsets, switched by
// show/hide only. A fieldset is never re-rendered, so an
// edit cannot be lost by moving between views.
//
// On top of the rail: an editor header (item context,
// undo/redo, the preview device toggle, full-screen, a
// save button), per-block design presets and a four-way
// visibility read into the serialised JSON, and an
// undo/redo history of whole-list snapshots. Undo is the
// one place fieldsets ARE rebuilt — from the snapshot,
// through the same templates the add flow clones — and
// the server still re-validates at save, so a restored
// state can never slip past validation.
//
// The preview pane beside the list is fed with the
// UNSAVED state: on every change (debounced) the module
// posts the form's current values to the form's own
// preview endpoint — the same endpoint and the same
// values the preview button sends — and shows the answer
// in the pane's iframe through `srcdoc`. srcdoc is what
// keeps the site's CSP untouched: the preview document
// has no response of its own to frame, so
// `frame-ancestors 'none'` and `X-Frame-Options: DENY`
// keep their full force on every real page. A srcdoc
// document shares the embedding page's origin, so the
// module can wire the preview's block wrappers directly:
// clicking a block on either side selects it on both.
(function () {
    // A compact combobox wiring for cloned fieldsets: the
    // main combobox module wires what exists at page load,
    // and a block added afterwards needs the same behaviour
    // (search filter + click to choose) for its picker.
    function wireCombobox(wrap) {
        const input = wrap.querySelector("[data-combobox-input]");
        const select = wrap.querySelector("[data-combobox-select]");
        if (!input || !select || wrap.classList.contains("is-enhanced")) {
            return;
        }
        wrap.classList.add("is-enhanced");
        const list = document.createElement("ul");
        list.className = "admin-combobox-list";
        list.hidden = true;
        wrap.appendChild(list);
        const chosen = () =>
            Array.from(select.options).find((o) => o.value !== "" && o.value === select.value);
        const syncInput = () => {
            const c = chosen();
            input.value = c ? c.textContent.trim() : "";
        };
        const close = () => {
            list.hidden = true;
        };
        const open = () => {
            const q = input.value.trim().toLowerCase();
            list.innerHTML = "";
            Array.from(select.options)
                .filter((o) => o.value !== "")
                .filter((o) => !q || o.textContent.trim().toLowerCase().includes(q))
                .forEach((o) => {
                    const li = document.createElement("li");
                    const btn = document.createElement("button");
                    btn.type = "button";
                    btn.className = "admin-combobox-option";
                    btn.textContent = o.textContent.trim();
                    btn.addEventListener("click", () => {
                        select.value = o.value;
                        select.dispatchEvent(new Event("change", { bubbles: true }));
                        syncInput();
                        close();
                    });
                    li.appendChild(btn);
                    list.appendChild(li);
                });
            list.hidden = list.children.length === 0;
        };
        input.addEventListener("focus", open);
        input.addEventListener("input", open);
        const toggle = wrap.querySelector("[data-combobox-toggle]");
        if (toggle) {
            toggle.addEventListener("click", () => {
                if (list.hidden) {
                    open();
                } else {
                    close();
                }
            });
        }
        document.addEventListener("click", (event) => {
            if (!wrap.contains(event.target)) {
                close();
            }
        });
        select.addEventListener("change", syncInput);
        syncInput();
    }

    // The design presets' default values: a select still
    // at its default writes nothing into the block's JSON,
    // keeping an untouched block's stored shape identical
    // to before design existed.
    const DESIGN_DEFAULTS = {
        bg: "none",
        pad_top: "none",
        pad_bottom: "none",
        width: "contained",
        align: "default",
    };

    const FAQ_ITEM_HTML =
        '<label class="pb-editor-field">質問<input type="text" data-faq-question value=""></label>' +
        '<label class="pb-editor-field">回答（Markdown）<textarea data-faq-answer rows="3"></textarea></label>' +
        '<button type="button" class="secondary-button" data-faq-remove>この質問を削除</button>';

    const initEditors = () =>
        document.querySelectorAll("[data-pb-editor]").forEach((root) => {
        const list = root.querySelector("[data-pb-list]");
        const json = root.querySelector("[data-pb-json]");
        const templates = root.querySelector(".pb-editor-templates");
        const frame = root.querySelector("[data-pb-preview-frame]");
        const detailBar = root.querySelector("[data-pb-detail-bar]");
        const detailTitle = root.querySelector("[data-pb-detail-title]");
        const pickerBar = root.querySelector("[data-pb-picker-bar]");
        const picker = root.querySelector("[data-pb-picker]");
        const stage = root.querySelector("[data-pb-preview-stage]");
        const form = root.closest("form");
        if (!list || !json || !templates || !form) {
            return;
        }
        const previewButton = form.querySelector("[data-preview]");
        const previewUrl = previewButton ? previewButton.dataset.preview : null;
        const cards = () =>
            Array.from(list.querySelectorAll(":scope > fieldset[data-block-type]"));
        // A group's fieldset contains its children's
        // fieldsets, so a block's own controls are the
        // ones whose nearest fieldset is the block itself.
        const own = (fs, selector) =>
            Array.from(fs.querySelectorAll(selector)).filter(
                (el) => el.closest("fieldset[data-block-type]") === fs
            );
        const ownOne = (fs, selector) => own(fs, selector)[0] || null;
        const field = (fieldset, name) => {
            const el = ownOne(fieldset, '[data-field="' + name + '"]');
            return el ? el.value : "";
        };
        const childCards = (fs) => {
            const box = ownOne(fs, "[data-pb-children]");
            return box
                ? Array.from(
                      box.querySelectorAll(":scope > fieldset[data-block-type]")
                  )
                : [];
        };
        // A block's path: its top-level index, dot-joined
        // with the child index inside a group ("2.1") —
        // the same addressing the preview wrappers carry.
        const pathOf = (fs) => {
            const parts = [];
            let node = fs;
            while (node && list.contains(node)) {
                const parent = node.parentElement;
                if (!parent) {
                    break;
                }
                const siblings = Array.from(
                    parent.querySelectorAll(":scope > fieldset[data-block-type]")
                );
                parts.unshift(siblings.indexOf(node));
                const group = parent.closest("fieldset[data-block-type]");
                node = group && list.contains(group) ? group : null;
            }
            return parts.join(".");
        };
        const fsAtPath = (path) => {
            if (path === "" || path == null) {
                return null;
            }
            const parts = String(path).split(".");
            let fs = cards()[parseInt(parts[0], 10)];
            for (let i = 1; i < parts.length && fs; i += 1) {
                fs = childCards(fs)[parseInt(parts[i], 10)];
            }
            return fs || null;
        };
        const allFieldsets = () =>
            Array.from(list.querySelectorAll("fieldset[data-block-type]"));

        // --- live preview ------------------------------------------------
        let previewTimer = null;
        let previewSeq = 0;
        let previewScroll = 0;
        let selectedPath = "";
        const markSelected = () => {
            allFieldsets().forEach((fs) => {
                fs.classList.toggle(
                    "pb-block-selected",
                    pathOf(fs) === selectedPath
                );
            });
            const doc = frame ? frame.contentDocument : null;
            if (doc) {
                doc.querySelectorAll("[data-block-index]").forEach((wrap) => {
                    wrap.classList.toggle(
                        "pb-preview-block-selected",
                        wrap.dataset.blockIndex === selectedPath
                    );
                });
            }
        };
        const selectBlock = (path, scrollPreview, scrollCard) => {
            selectedPath = path;
            markSelected();
            if (scrollPreview && frame && frame.contentDocument) {
                const wrap = frame.contentDocument.querySelector(
                    '[data-block-index="' + path + '"]'
                );
                if (wrap) {
                    wrap.scrollIntoView({ block: "center" });
                }
            }
            if (scrollCard) {
                const card = fsAtPath(path);
                if (card) {
                    card.scrollIntoView({ block: "nearest" });
                }
            }
            applyView();
        };

        // --- rail views --------------------------------------------------
        let view = "list";
        const applyView = () => {
            root.classList.toggle("pb-view-list", view === "list");
            root.classList.toggle("pb-view-detail", view === "detail");
            root.classList.toggle("pb-view-picker", view === "picker");
            if (detailBar) {
                detailBar.hidden = view !== "detail";
            }
            if (pickerBar) {
                pickerBar.hidden = view !== "picker";
            }
            if (picker) {
                picker.hidden = view !== "picker";
            }
            allFieldsets().forEach((fs) => {
                const path = pathOf(fs);
                fs.classList.toggle(
                    "pb-detail-active",
                    view === "detail" && path === selectedPath
                );
                fs.classList.toggle(
                    "pb-detail-ancestor",
                    view === "detail" &&
                        selectedPath.startsWith(path + ".")
                );
            });
            if (view === "detail" && detailTitle) {
                const active = fsAtPath(selectedPath);
                const titleOf = (fs) => {
                    const title = fs
                        ? fs.querySelector(".pb-editor-block-title")
                        : null;
                    return title ? title.textContent : "";
                };
                let label = titleOf(active);
                // A child's drill-in shows its breadcrumb:
                // the group's name, then the child's.
                if (active && selectedPath.includes(".")) {
                    const parent = fsAtPath(
                        selectedPath.split(".").slice(0, -1).join(".")
                    );
                    label = titleOf(parent) + " › " + label;
                }
                detailTitle.textContent = label;
            }
            // Code mode belongs to the drilled-in block:
            // any navigation away from it (back to the
            // list, into another block, into the picker)
            // leaves the mode — classes only, no state
            // is lost by leaving.
            if (
                codeModeFs &&
                (view !== "detail" || pathOf(codeModeFs) !== selectedPath)
            ) {
                exitCodeMode();
            }
        };
        const openDetail = (path, scrollPreview) => {
            if (!fsAtPath(path)) {
                return;
            }
            view = "detail";
            selectBlock(path, scrollPreview, false);
            if (detailBar) {
                detailBar.scrollIntoView({ block: "nearest" });
            }
            const active = fsAtPath(path);
            if (active) {
                // A code field hidden in the list view
                // re-syncs its gutter against the
                // now-visible textarea.
                window.requestAnimationFrame(() =>
                    refreshCodeFieldsIn(active)
                );
            }
        };
        // Back steps out one level: a child's drill-in
        // returns to its group's drill-in, a top-level
        // drill-in to the list.
        const backOne = () => {
            if (selectedPath.includes(".")) {
                openDetail(selectedPath.split(".").slice(0, -1).join("."), false);
                return;
            }
            view = "list";
            applyView();
            const card = fsAtPath(selectedPath);
            if (card) {
                card.scrollIntoView({ block: "nearest" });
            }
        };
        // The picker's target: the top-level list, or one
        // group's child list when a group's add-child
        // button opened it (groups are filtered out of the
        // cards then — containers never nest).
        let pickerTarget = null;
        const openPicker = (target) => {
            pickerTarget = target || null;
            view = "picker";
            if (picker) {
                picker
                    .querySelectorAll("[data-pb-add-type]")
                    .forEach((card) => {
                        card.style.display =
                            pickerTarget &&
                            card.dataset.pbAddType === "group"
                                ? "none"
                                : "";
                    });
            }
            applyView();
            if (pickerBar) {
                pickerBar.scrollIntoView({ block: "nearest" });
            }
        };
        const backFromPicker = () => {
            if (pickerTarget) {
                const target = pickerTarget;
                pickerTarget = null;
                openDetail(pathOf(target), false);
                return;
            }
            view = "list";
            applyView();
        };
        // The preview device toggle: editor-side only — a
        // width on the iframe's stage. The preview content
        // and its endpoint do not change.
        let currentDevice = "desktop";
        // Device-limited blocks stay visible in the
        // preview (the operator is editing them) but are
        // dimmed + badged when they would not show on the
        // current preview device — the marking is
        // preview-only; the storefront hides them by CSS.
        const applyDeviceMarks = () => {
            const doc = frame ? frame.contentDocument : null;
            if (!doc) {
                return;
            }
            doc.querySelectorAll("[data-visibility]").forEach((wrap) => {
                wrap.classList.toggle(
                    "pb-preview-block-deviceoff",
                    wrap.dataset.visibility !== currentDevice
                );
            });
        };
        const setDevice = (device) => {
            currentDevice = device;
            if (stage) {
                stage.classList.toggle("pb-stage-mobile", device === "mobile");
            }
            root.querySelectorAll("[data-pb-device]").forEach((btn) => {
                const active = btn.dataset.pbDevice === device;
                btn.classList.toggle("is-active", active);
                btn.setAttribute("aria-pressed", active ? "true" : "false");
            });
            applyDeviceMarks();
        };
        const refreshPreview = () => {
            if (!frame || !previewUrl) {
                return;
            }
            // The same values the preview button posts: every
            // hidden field of the form (the CSRF token, the
            // form ticket and the blocks JSON among them)
            // plus the visible title / body / format.
            const params = new URLSearchParams();
            form.querySelectorAll('input[type="hidden"]').forEach((input) => {
                if (input.name) {
                    params.set(input.name, input.value);
                }
            });
            const title =
                form.querySelector('input[name="title"]') ||
                form.querySelector('input[name="name"]');
            params.set("title", title ? title.value : "");
            const body = form.querySelector('textarea[name="body_md"]');
            params.set("body_md", body ? body.value : "");
            const format = form.querySelector('input[name="format"]:checked');
            params.set("format", format ? format.value : "markdown");
            const customCss = form.querySelector('textarea[name="custom_css"]');
            params.set("custom_css", customCss ? customCss.value : "");
            const seq = ++previewSeq;
            fetch(previewUrl, {
                method: "POST",
                headers: { "Content-Type": "application/x-www-form-urlencoded" },
                body: params.toString(),
                credentials: "same-origin",
            })
                .then((res) => res.text())
                .then((html) => {
                    if (seq !== previewSeq) {
                        return; // a newer edit already replaced this answer
                    }
                    if (frame.contentWindow) {
                        previewScroll = frame.contentWindow.scrollY;
                    }
                    frame.srcdoc = html;
                })
                .catch(() => {
                    // A failed preview keeps the last good
                    // frame; the next edit retries.
                });
        };
        const schedulePreview = () => {
            window.clearTimeout(previewTimer);
            previewTimer = window.setTimeout(refreshPreview, 600);
        };
        if (frame) {
            frame.addEventListener("load", () => {
                const doc = frame.contentDocument;
                if (!doc) {
                    return;
                }
                // Clicking a block in the preview selects its
                // editor card. Navigation and the storefront
                // scripts' own click handling stay out of the
                // preview: the click is the selection gesture
                // here, nothing else.
                doc.querySelectorAll("[data-block-index]").forEach((wrap) => {
                    wrap.addEventListener("click", (event) => {
                        event.preventDefault();
                        event.stopPropagation();
                        openDetail(wrap.dataset.blockIndex, false);
                    });
                });
                markSelected();
                applyDeviceMarks();
                if (frame.contentWindow) {
                    frame.contentWindow.scrollTo(0, previewScroll);
                }
            });
        }
        form.addEventListener("input", schedulePreview);

        // --- serialising ---------------------------------------------------
        // The rail row's content hint follows the fields:
        // the same rough rule the server renders initially
        // (the block's own words — a headline, a caption,
        // the picked item's name, the FAQ pair count).
        const refreshHint = (fs) => {
            const hint = fs.querySelector("[data-pb-hint]");
            if (!hint) {
                return;
            }
            const type = fs.dataset.blockType;
            let text = "";
            if (type === "hero" || type === "image_text") {
                text = field(fs, "headline");
            } else if (type === "rich_text") {
                text = field(fs, "body")
                    .split("\n")[0]
                    .replace(/^[#>*\s]+/, "")
                    .trim();
            } else if (type === "image") {
                text = field(fs, "caption") || field(fs, "alt");
            } else if (type === "product" || type === "category") {
                const name = type === "product" ? "product_id" : "category_id";
                const select = fs.querySelector('[data-field="' + name + '"]');
                const chosen = select
                    ? Array.from(select.options).find(
                          (o) => o.value !== "" && o.value === select.value
                      )
                    : null;
                text = chosen ? chosen.textContent.trim() : "";
            } else if (type === "cta") {
                text = field(fs, "text");
            } else if (type === "faq") {
                text = fs.querySelectorAll("[data-faq-item]").length + "件の質問";
            } else if (type === "spacer") {
                text = field(fs, "style") === "divider" ? "区切り線" : "余白";
            } else if (type === "html") {
                text = field(fs, "html")
                    .replace(/<[^>]*>/g, " ")
                    .replace(/\s+/g, " ")
                    .trim();
            } else if (type === "slideshow") {
                text =
                    fs.querySelectorAll(
                        "[data-slide-item]:not([data-slide-template])"
                    ).length + "枚の画像";
            } else if (type === "featured_product") {
                const select = fs.querySelector('[data-field="product_id"]');
                const chosen = select
                    ? Array.from(select.options).find(
                          (o) => o.value !== "" && o.value === select.value
                      )
                    : null;
                text = chosen ? chosen.textContent.trim() : "";
            } else if (type === "columns") {
                const first = fs.querySelector(
                    "[data-column-item]:not([data-column-template]) [data-column-title]"
                );
                text = first ? first.value : "";
            } else if (type === "category_list") {
                const names = [];
                fs.querySelectorAll(
                    "[data-catlist-item]:not([data-catlist-template])"
                ).forEach((row) => {
                    const select = row.querySelector('[data-field="category_id"]');
                    const chosen = select
                        ? Array.from(select.options).find(
                              (o) => o.value !== "" && o.value === select.value
                          )
                        : null;
                    if (chosen) {
                        names.push(chosen.textContent.trim());
                    }
                });
                text = names.join("、");
            } else if (type === "product_grid") {
                const source = field(fs, "source");
                if (source === "manual") {
                    text =
                        "手動 " +
                        fs.querySelectorAll(
                            "[data-grid-item]:not([data-grid-template])"
                        ).length +
                        "件";
                } else {
                    text =
                        (source === "ranking" ? "人気 " : "新着 ") +
                        (field(fs, "count") || "8") +
                        "件";
                }
            } else if (type === "latest_posts") {
                text = "記事 " + (field(fs, "count") || "3") + "件";
            } else if (type === "newsletter") {
                text = field(fs, "heading");
            } else if (type === "recent_reviews") {
                text = "レビュー " + (field(fs, "count") || "3") + "件";
            } else if (type === "group") {
                text = childCards(fs).length + "件のブロック";
            }
            hint.textContent = text;
        };
        // One fieldset to its block object: the type's
        // own fields, then the shared visibility/design
        // tail. A group recurses into its child fieldsets
        // — the stored JSON nests exactly as the rail does.
        const serializeOne = (fs) => {
            refreshHint(fs);
            const type = fs.dataset.blockType;
            const finish = (block) => {
                const visibility = ownOne(fs, "[data-pb-visibility]");
                if (visibility && visibility.value !== "all") {
                    block.visibility = visibility.value;
                }
                const design = {};
                own(fs, "[data-design]").forEach((sel) => {
                    const key = sel.dataset.design;
                    if (sel.value !== DESIGN_DEFAULTS[key]) {
                        design[key] = sel.value;
                    }
                });
                if (Object.keys(design).length > 0) {
                    block.design = design;
                }
                return block;
            };
            if (type === "hero") {
                return finish({
                    type,
                    headline: field(fs, "headline"),
                    subtext: field(fs, "subtext"),
                    image_path: field(fs, "image_path"),
                    cta_label: field(fs, "cta_label"),
                    cta_url: field(fs, "cta_url"),
                });
            } else if (type === "rich_text") {
                return finish({ type, body: field(fs, "body") });
            } else if (type === "image") {
                return finish({
                    type,
                    image_path: field(fs, "image_path"),
                    caption: field(fs, "caption"),
                    alt: field(fs, "alt"),
                    link_url: field(fs, "link_url"),
                });
            } else if (type === "image_text") {
                return finish({
                    type,
                    image_path: field(fs, "image_path"),
                    headline: field(fs, "headline"),
                    body: field(fs, "body"),
                    image_side: field(fs, "image_side"),
                });
            } else if (type === "product") {
                return finish({ type, product_id: parseInt(field(fs, "product_id"), 10) || 0 });
            } else if (type === "category") {
                return finish({
                    type,
                    category_id: parseInt(field(fs, "category_id"), 10) || 0,
                });
            } else if (type === "cta") {
                return finish({
                    type,
                    text: field(fs, "text"),
                    button_label: field(fs, "button_label"),
                    button_url: field(fs, "button_url"),
                });
            } else if (type === "faq") {
                const items = [];
                fs.querySelectorAll("[data-faq-item]").forEach((item) => {
                    items.push({
                        question: item.querySelector("[data-faq-question]").value,
                        answer: item.querySelector("[data-faq-answer]").value,
                    });
                });
                return finish({ type, items });
            } else if (type === "spacer") {
                return finish({ type, style: field(fs, "style") });
            } else if (type === "html") {
                return finish({ type, html: field(fs, "html") });
            } else if (type === "slideshow") {
                const slides = [];
                fs.querySelectorAll(
                    "[data-slide-item]:not([data-slide-template])"
                ).forEach((row) => {
                    slides.push({
                        image_path: row.querySelector("[data-slide-image]").value,
                        caption: row.querySelector("[data-slide-caption]").value,
                    });
                });
                return finish({ type, slides });
            } else if (type === "featured_product") {
                return finish({
                    type,
                    product_id: parseInt(field(fs, "product_id"), 10) || 0,
                    description: field(fs, "description"),
                });
            } else if (type === "columns") {
                const items = [];
                fs.querySelectorAll(
                    "[data-column-item]:not([data-column-template])"
                ).forEach((row) => {
                    items.push({
                        title: row.querySelector("[data-column-title]").value,
                        text: row.querySelector("[data-column-text]").value,
                        image_path: row.querySelector("[data-column-image]").value,
                        link_url: row.querySelector("[data-column-link]").value,
                    });
                });
                return finish({ type, items });
            } else if (type === "category_list") {
                const category_ids = [];
                fs.querySelectorAll(
                    "[data-catlist-item]:not([data-catlist-template])"
                ).forEach((row) => {
                    const select = row.querySelector('[data-field="category_id"]');
                    category_ids.push(
                        parseInt(select ? select.value : "", 10) || 0
                    );
                });
                return finish({ type, category_ids });
            } else if (type === "product_grid") {
                const product_ids = [];
                fs.querySelectorAll(
                    "[data-grid-item]:not([data-grid-template])"
                ).forEach((row) => {
                    const select = row.querySelector('[data-field="product_id"]');
                    product_ids.push(
                        parseInt(select ? select.value : "", 10) || 0
                    );
                });
                return finish({
                    type,
                    source: field(fs, "source") || "newest",
                    count: parseInt(field(fs, "count"), 10) || 8,
                    product_ids,
                });
            } else if (type === "latest_posts") {
                return finish({
                    type,
                    count: parseInt(field(fs, "count"), 10) || 3,
                });
            } else if (type === "newsletter") {
                return finish({
                    type,
                    heading: field(fs, "heading"),
                    note: field(fs, "note"),
                });
            } else if (type === "recent_reviews") {
                return finish({
                    type,
                    count: parseInt(field(fs, "count"), 10) || 3,
                });
                } else if (type === "group") {
                return finish({
                    type,
                    children: childCards(fs).map(serializeOne),
                });
            }
            return finish({ type });
        };
        const serialize = () => {
            const blocks = cards().map(serializeOne);
            json.value = JSON.stringify(blocks);
            schedulePreview();
            if (!restoring) {
                scheduleHistory();
            }
            refreshMoveTargets();
        };
        root.addEventListener("input", serialize);
        root.addEventListener("change", serialize);

        // A cloned fieldset's comboboxes carry the wiring of
        // the original (a generated list, the enhanced mark):
        // strip both and wire them fresh, so the clone's
        // picker reads its own select.
        const rewireComboboxes = (node) => {
            node.querySelectorAll("[data-combobox]").forEach((wrap) => {
                const generated = wrap.querySelector(".admin-combobox-list");
                if (generated) {
                    generated.remove();
                }
                wrap.classList.remove("is-enhanced");
                wireCombobox(wrap);
            });
        };
        const addFromTemplate = (type) => {
            const template = templates.querySelector(
                'fieldset[data-block-type="' + type + '"]'
            );
            if (!template) {
                return;
            }
            const clone = template.cloneNode(true);
            clone.removeAttribute("hidden");
            clone.removeAttribute("data-block-template");
            const box = pickerTarget
                ? ownOne(pickerTarget, "[data-pb-children]")
                : list;
            if (!box) {
                return;
            }
            box.appendChild(clone);
            pickerTarget = null;
            rewireComboboxes(clone);
            refreshCodeFieldsIn(clone);
            serialize();
            pushHistory();
            openDetail(pathOf(clone), true);
        };

        // The level-move select on each leaf's drill-in:
        // options rebuilt from the live list (top level,
        // plus each group by its position). Groups carry
        // no select — they cannot move into a group.
        const refreshMoveTargets = () => {
            const groups = cards().filter(
                (fs) => fs.dataset.blockType === "group"
            );
            allFieldsets().forEach((fs) => {
                const select = ownOne(fs, "[data-pb-move-target]");
                if (!select) {
                    return;
                }
                const parentGroup = fs.parentElement
                    ? fs.parentElement.closest("fieldset[data-block-type]")
                    : null;
                // The rebuild must not clobber a choice the
                // operator just made: serialise runs on the
                // same change event BEFORE the move handler
                // reads the select, so the picked value is
                // carried across the rebuild and the handler
                // still sees it.
                const picked = select.value;
                select.innerHTML = "";
                const placeholder = document.createElement("option");
                placeholder.value = "";
                placeholder.textContent = "移動先を選ぶ";
                select.appendChild(placeholder);
                if (parentGroup) {
                    const top = document.createElement("option");
                    top.value = "top";
                    top.textContent = "トップレベル";
                    select.appendChild(top);
                }
                groups.forEach((group) => {
                    if (group === fs || group === parentGroup) {
                        return;
                    }
                    const option = document.createElement("option");
                    option.value = "g" + cards().indexOf(group);
                    option.textContent =
                        "グループ" + (cards().indexOf(group) + 1);
                    select.appendChild(option);
                });
                select.value = Array.from(select.options).some(
                    (option) => option.value === picked
                )
                    ? picked
                    : "";
            });
        };

        // --- undo / redo ---------------------------------------------------
        // The history is a stack of whole-list snapshots
        // (the hidden field's JSON). Mutations push through
        // serialize's debounce for typing and immediately
        // for structural actions; undo rebuilds the
        // fieldsets from the snapshot through the same
        // templates the add flow clones, then re-serialises
        // — the restored state is exactly what the form
        // would submit, and the server validates it at save
        // as always.
        let history = [];
        let historyIndex = -1;
        let restoring = false;
        let historyTimer = null;
        const undoButton = root.querySelector("[data-pb-undo]");
        const redoButton = root.querySelector("[data-pb-redo]");
        const syncHistoryButtons = () => {
            if (undoButton) {
                undoButton.disabled = historyIndex <= 0;
            }
            if (redoButton) {
                redoButton.disabled = historyIndex >= history.length - 1;
            }
        };
        const pushHistory = () => {
            if (restoring) {
                return;
            }
            const snapshot = json.value;
            if (historyIndex >= 0 && history[historyIndex] === snapshot) {
                syncHistoryButtons();
                return;
            }
            history = history.slice(0, historyIndex + 1);
            history.push(snapshot);
            if (history.length > 50) {
                history.shift();
            }
            historyIndex = history.length - 1;
            syncHistoryButtons();
        };
        const scheduleHistory = () => {
            window.clearTimeout(historyTimer);
            historyTimer = window.setTimeout(pushHistory, 800);
        };
        const setField = (fs, name, value) => {
            const el = ownOne(fs, '[data-field="' + name + '"]');
            if (el) {
                el.value = value == null ? "" : String(value);
            }
        };
        const syncVisibility = (fs) => {
            const select = ownOne(fs, "[data-pb-visibility]");
            if (!select) {
                return;
            }
            const labels = {
                none: "非表示",
                desktop: "PCのみ",
                mobile: "モバイルのみ",
            };
            fs.classList.toggle(
                "pb-editor-block-hidden",
                select.value === "none"
            );
            const badge = ownOne(fs, "[data-pb-hidden-badge]");
            if (badge) {
                badge.textContent = labels[select.value] || "";
                badge.hidden = select.value === "all";
            }
        };
        const cloneRow = (container, templateSelector) => {
            const templateRow = container
                ? container.querySelector(templateSelector)
                : null;
            if (!templateRow) {
                return null;
            }
            const row = templateRow.cloneNode(true);
            row.hidden = false;
            row.removeAttribute("data-slide-template");
            row.removeAttribute("data-column-template");
            row.removeAttribute("data-catlist-template");
            row.removeAttribute("data-grid-template");
            container.appendChild(row);
            return row;
        };
        const fillRows = (fs, containerSel, rowSel, templateSel, items, fill) => {
            const container = fs.querySelector(containerSel);
            if (!container) {
                return;
            }
            container.querySelectorAll(rowSel).forEach((row) => row.remove());
            items.forEach((item) => {
                const row = cloneRow(container, templateSel);
                if (row) {
                    fill(row, item);
                }
            });
        };
        const fillFieldset = (fs, block) => {
            const type = block.type;
            if (type === "hero") {
                setField(fs, "headline", block.headline);
                setField(fs, "subtext", block.subtext);
                setField(fs, "image_path", block.image_path);
                setField(fs, "cta_label", block.cta_label);
                setField(fs, "cta_url", block.cta_url);
            } else if (type === "rich_text") {
                setField(fs, "body", block.body);
            } else if (type === "image") {
                setField(fs, "image_path", block.image_path);
                setField(fs, "caption", block.caption);
                setField(fs, "alt", block.alt);
                setField(fs, "link_url", block.link_url);
            } else if (type === "image_text") {
                setField(fs, "image_path", block.image_path);
                setField(fs, "headline", block.headline);
                setField(fs, "body", block.body);
                setField(fs, "image_side", block.image_side || "left");
            } else if (type === "product") {
                setField(fs, "product_id", block.product_id);
            } else if (type === "category") {
                setField(fs, "category_id", block.category_id);
            } else if (type === "cta") {
                setField(fs, "text", block.text);
                setField(fs, "button_label", block.button_label);
                setField(fs, "button_url", block.button_url);
            } else if (type === "faq") {
                const container = fs.querySelector("[data-faq-items]");
                if (container) {
                    container.innerHTML = "";
                    (block.items || []).forEach((item) => {
                        const row = document.createElement("div");
                        row.className = "pb-faq-item-edit";
                        row.setAttribute("data-faq-item", "");
                        row.innerHTML = FAQ_ITEM_HTML;
                        row.querySelector("[data-faq-question]").value =
                            item.question || "";
                        row.querySelector("[data-faq-answer]").value =
                            item.answer || "";
                        container.appendChild(row);
                    });
                }
            } else if (type === "spacer") {
                setField(fs, "style", block.style || "space");
            } else if (type === "html") {
                setField(fs, "html", block.html);
            } else if (type === "slideshow") {
                fillRows(
                    fs,
                    "[data-slide-items]",
                    "[data-slide-item]:not([data-slide-template])",
                    "[data-slide-template]",
                    block.slides || [],
                    (row, slide) => {
                        row.querySelector("[data-slide-image]").value =
                            slide.image_path || "";
                        row.querySelector("[data-slide-caption]").value =
                            slide.caption || "";
                    }
                );
            } else if (type === "featured_product") {
                setField(fs, "product_id", block.product_id);
                setField(fs, "description", block.description);
            } else if (type === "columns") {
                fillRows(
                    fs,
                    "[data-column-items]",
                    "[data-column-item]:not([data-column-template])",
                    "[data-column-template]",
                    block.items || [],
                    (row, item) => {
                        row.querySelector("[data-column-title]").value =
                            item.title || "";
                        row.querySelector("[data-column-text]").value =
                            item.text || "";
                        row.querySelector("[data-column-image]").value =
                            item.image_path || "";
                        row.querySelector("[data-column-link]").value =
                            item.link_url || "";
                    }
                );
            } else if (type === "category_list") {
                fillRows(
                    fs,
                    "[data-catlist-items]",
                    "[data-catlist-item]:not([data-catlist-template])",
                    "[data-catlist-template]",
                    block.category_ids || [],
                    (row, id) => {
                        const select = row.querySelector(
                            '[data-field="category_id"]'
                        );
                        if (select) {
                            select.value = String(id);
                        }
                    }
                );
            } else if (type === "product_grid") {
                setField(fs, "source", block.source || "newest");
                setField(fs, "count", block.count || 8);
                fillRows(
                    fs,
                    "[data-grid-items]",
                    "[data-grid-item]:not([data-grid-template])",
                    "[data-grid-template]",
                    block.product_ids || [],
                    (row, id) => {
                        const select = row.querySelector(
                            '[data-field="product_id"]'
                        );
                        if (select) {
                            select.value = String(id);
                        }
                    }
                );
            } else if (type === "latest_posts") {
                setField(fs, "count", block.count || 3);
            } else if (type === "newsletter") {
                setField(fs, "heading", block.heading);
                setField(fs, "note", block.note);
            } else if (type === "recent_reviews") {
                setField(fs, "count", block.count || 3);
            } else if (type === "group") {
                const box = ownOne(fs, "[data-pb-children]");
                if (box) {
                    box.innerHTML = "";
                    (block.children || []).forEach((child) => {
                        const childFs = buildFieldset(child);
                        if (childFs) {
                            box.appendChild(childFs);
                        }
                    });
                }
            }
            const visibility = ownOne(fs, "[data-pb-visibility]");
            if (visibility) {
                visibility.value = block.visibility || "all";
                syncVisibility(fs);
            }
            own(fs, "[data-design]").forEach((sel) => {
                const key = sel.dataset.design;
                sel.value =
                    (block.design && block.design[key]) || DESIGN_DEFAULTS[key];
            });
            rewireComboboxes(fs);
            refreshHint(fs);
        };
        const buildFieldset = (block) => {
            const template = templates.querySelector(
                'fieldset[data-block-type="' + block.type + '"]'
            );
            if (!template) {
                return null;
            }
            const clone = template.cloneNode(true);
            clone.removeAttribute("hidden");
            clone.removeAttribute("data-block-template");
            fillFieldset(clone, block);
            return clone;
        };
        const restoreSnapshot = (snapshot) => {
            restoring = true;
            let blocks = [];
            try {
                blocks = JSON.parse(snapshot || "[]");
            } catch (ignored) {
                blocks = [];
            }
            list.innerHTML = "";
            blocks.forEach((block) => {
                const fs = buildFieldset(block);
                if (fs) {
                    list.appendChild(fs);
                }
            });
            selectedPath = "";
            view = "list";
            applyView();
            restoring = false;
            serialize();
            refreshCodeFieldsIn(list);
            syncHistoryButtons();
            // The rebuild fires no input events of its
            // own: tell the form (the unsaved-changes
            // guard and the preview scheduler listen
            // there) that the state changed.
            form.dispatchEvent(new Event("input", { bubbles: true }));
        };
        const undo = () => {
            if (historyIndex > 0) {
                historyIndex -= 1;
                restoreSnapshot(history[historyIndex]);
            }
        };
        const redo = () => {
            if (historyIndex < history.length - 1) {
                historyIndex += 1;
                restoreSnapshot(history[historyIndex]);
            }
        };
        root.addEventListener("keydown", (event) => {
            if (!(event.ctrlKey || event.metaKey)) {
                return;
            }
            const key = event.key.toLowerCase();
            if (key === "z" && !event.shiftKey) {
                event.preventDefault();
                undo();
            } else if ((key === "z" && event.shiftKey) || key === "y") {
                event.preventDefault();
                redo();
            }
        });

        // --- full-screen mode ----------------------------------------------
        const fullscreenButton = root.querySelector("[data-pb-fullscreen]");
        const exitFullscreenButton = root.querySelector(
            "[data-pb-exit-fullscreen]"
        );
        const setFullscreen = (on) => {
            root.classList.toggle("pb-editor-fullscreen", on);
            if (fullscreenButton) {
                fullscreenButton.hidden = on;
            }
            if (exitFullscreenButton) {
                exitFullscreenButton.hidden = !on;
            }
        };
        document.addEventListener("keydown", (event) => {
            if (
                event.key === "Escape" &&
                root.classList.contains("pb-editor-fullscreen")
            ) {
                setFullscreen(false);
            }
        });

        // --- code mode -------------------------------------------------
        // The HTML block's wide editing mode: a layout
        // state on the workspace — the preview pane
        // collapses, the drill-in takes the full width,
        // the code field grows tall. Entering and
        // leaving move classes only: no fieldset is
        // rebuilt, the hidden JSON is untouched, and the
        // live preview keeps following the same
        // serialise-then-post path while the operator
        // types. applyView retires the mode whenever the
        // drill-in moves to another block or view, so at
        // most one block is ever in code mode.
        let codeModeFs = null;
        const setCodeToggle = (fs, on) => {
            const btn = ownOne(fs, "[data-pb-code-toggle]");
            if (btn) {
                btn.textContent = on ? "戻す" : "コードを広く編集";
                btn.setAttribute("aria-pressed", on ? "true" : "false");
            }
        };
        const exitCodeMode = () => {
            if (codeModeFs) {
                codeModeFs.classList.remove("pb-code-active");
                setCodeToggle(codeModeFs, false);
                codeModeFs = null;
            }
            root.classList.remove("pb-code-mode");
        };
        const enterCodeMode = (fs) => {
            exitCodeMode();
            codeModeFs = fs;
            fs.classList.add("pb-code-active");
            root.classList.add("pb-code-mode");
            setCodeToggle(fs, true);
            const ta = ownOne(fs, "textarea[data-code-field]");
            if (ta) {
                window.requestAnimationFrame(() => refreshCodeField(ta));
            }
        };

        // The header's item title follows the form's title
        // field as it is typed.
        const titleInput =
            form.querySelector('input[name="title"]') ||
            form.querySelector('input[name="name"]');
        const itemTitle = root.querySelector("[data-pb-item-title]");
        if (titleInput && itemTitle) {
            titleInput.addEventListener("input", () => {
                itemTitle.textContent = titleInput.value;
            });
        }

        root.addEventListener("click", (event) => {
            const openBtn = event.target.closest("[data-pb-open]");
            if (openBtn) {
                const fs = openBtn.closest("fieldset[data-block-type]");
                if (fs && list.contains(fs)) {
                    openDetail(pathOf(fs), true);
                }
                return;
            }
            if (event.target.closest("[data-pb-back]")) {
                backOne();
                return;
            }
            if (event.target.closest("[data-pb-back-picker]")) {
                backFromPicker();
                return;
            }
            if (event.target.closest("[data-pb-open-picker]")) {
                openPicker(null);
                return;
            }
            const addChildBtn = event.target.closest("[data-pb-add-child]");
            if (addChildBtn) {
                const fs = addChildBtn.closest("fieldset[data-block-type]");
                if (fs) {
                    openPicker(fs);
                }
                return;
            }
            const codeBtn = event.target.closest("[data-pb-code-toggle]");
            if (codeBtn) {
                const fs = codeBtn.closest("fieldset[data-block-type]");
                if (fs && list.contains(fs)) {
                    if (codeModeFs === fs) {
                        exitCodeMode();
                    } else {
                        enterCodeMode(fs);
                    }
                }
                return;
            }
            const deviceBtn = event.target.closest("[data-pb-device]");
            if (deviceBtn) {
                setDevice(deviceBtn.dataset.pbDevice);
                return;
            }
            const addCard = event.target.closest("[data-pb-add-type]");
            if (addCard) {
                addFromTemplate(addCard.dataset.pbAddType);
                return;
            }
            const dupBtn = event.target.closest("[data-pb-duplicate]");
            if (dupBtn) {
                const fs = dupBtn.closest("fieldset[data-block-type]");
                const clone = fs.cloneNode(true);
                clone.removeAttribute("draggable");
                clone.classList.remove("pb-block-selected");
                fs.after(clone);
                rewireComboboxes(clone);
                refreshCodeFieldsIn(clone);
                serialize();
                pushHistory();
                openDetail(pathOf(clone), true);
                return;
            }
            const removeBtn = event.target.closest("[data-pb-remove]");
            if (removeBtn) {
                const fs = removeBtn.closest("fieldset[data-block-type]");
                const path = pathOf(fs);
                const parentPath = path.includes(".")
                    ? path.split(".").slice(0, -1).join(".")
                    : "";
                fs.remove();
                serialize();
                pushHistory();
                if (parentPath && fsAtPath(parentPath)) {
                    openDetail(parentPath, false);
                } else {
                    selectedPath = "";
                    view = "list";
                    applyView();
                }
                return;
            }
            const moveBtn = event.target.closest("[data-pb-move]");
            if (moveBtn) {
                const fs = moveBtn.closest("fieldset[data-block-type]");
                if (moveBtn.dataset.pbMove === "up" && fs.previousElementSibling) {
                    fs.parentNode.insertBefore(fs, fs.previousElementSibling);
                }
                if (moveBtn.dataset.pbMove === "down" && fs.nextElementSibling) {
                    fs.parentNode.insertBefore(fs.nextElementSibling, fs);
                }
                serialize();
                pushHistory();
                selectBlock(pathOf(fs), true, false);
                return;
            }
            if (event.target.closest("[data-pb-undo]")) {
                undo();
                return;
            }
            if (event.target.closest("[data-pb-redo]")) {
                redo();
                return;
            }
            if (event.target.closest("[data-pb-fullscreen]")) {
                setFullscreen(true);
                return;
            }
            if (event.target.closest("[data-pb-exit-fullscreen]")) {
                setFullscreen(false);
                return;
            }
            const slideAdd = event.target.closest("[data-slide-add]");
            if (slideAdd) {
                const container = slideAdd
                    .closest("fieldset[data-block-type]")
                    .querySelector("[data-slide-items]");
                cloneRow(container, "[data-slide-template]");
                serialize();
                pushHistory();
                return;
            }
            const slideRemove = event.target.closest("[data-slide-remove]");
            if (slideRemove) {
                slideRemove.closest("[data-slide-item]").remove();
                serialize();
                pushHistory();
                return;
            }
            const columnAdd = event.target.closest("[data-column-add]");
            if (columnAdd) {
                const container = columnAdd
                    .closest("fieldset[data-block-type]")
                    .querySelector("[data-column-items]");
                cloneRow(container, "[data-column-template]");
                serialize();
                pushHistory();
                return;
            }
            const columnRemove = event.target.closest("[data-column-remove]");
            if (columnRemove) {
                columnRemove.closest("[data-column-item]").remove();
                serialize();
                pushHistory();
                return;
            }
            const catlistAdd = event.target.closest("[data-catlist-add]");
            if (catlistAdd) {
                const container = catlistAdd
                    .closest("fieldset[data-block-type]")
                    .querySelector("[data-catlist-items]");
                const row = cloneRow(container, "[data-catlist-template]");
                if (row) {
                    rewireComboboxes(row);
                }
                serialize();
                pushHistory();
                return;
            }
            const catlistRemove = event.target.closest("[data-catlist-remove]");
            if (catlistRemove) {
                catlistRemove.closest("[data-catlist-item]").remove();
                serialize();
                pushHistory();
                return;
            }
            const gridAdd = event.target.closest("[data-grid-add]");
            if (gridAdd) {
                const container = gridAdd
                    .closest("fieldset[data-block-type]")
                    .querySelector("[data-grid-items]");
                const row = cloneRow(container, "[data-grid-template]");
                if (row) {
                    rewireComboboxes(row);
                }
                serialize();
                pushHistory();
                return;
            }
            const gridRemove = event.target.closest("[data-grid-remove]");
            if (gridRemove) {
                gridRemove.closest("[data-grid-item]").remove();
                serialize();
                pushHistory();
                return;
            }
            const faqAdd = event.target.closest("[data-faq-add]");
            if (faqAdd) {
                const items = faqAdd
                    .closest("fieldset[data-block-type]")
                    .querySelector("[data-faq-items]");
                const item = document.createElement("div");
                item.className = "pb-faq-item-edit";
                item.setAttribute("data-faq-item", "");
                item.innerHTML = FAQ_ITEM_HTML;
                items.appendChild(item);
                serialize();
                pushHistory();
                return;
            }
            const faqRemove = event.target.closest("[data-faq-remove]");
            if (faqRemove) {
                faqRemove.closest("[data-faq-item]").remove();
                serialize();
                pushHistory();
            }
        });

        // The visibility select's visible state: a `none`
        // block's card dims and the rail badge follows the
        // choice. (Serialising reads the select itself,
        // through the change listener.)
        root.addEventListener("change", (event) => {
            const select = event.target.closest("[data-pb-visibility]");
            if (select) {
                syncVisibility(select.closest("fieldset[data-block-type]"));
                return;
            }
            const moveSelect = event.target.closest("[data-pb-move-target]");
            if (moveSelect && moveSelect.value) {
                const fs = moveSelect.closest("fieldset[data-block-type]");
                const target = moveSelect.value;
                if (target === "top") {
                    list.appendChild(fs);
                } else if (target.startsWith("g")) {
                    const group = cards()[parseInt(target.slice(1), 10)];
                    const box = group
                        ? ownOne(group, "[data-pb-children]")
                        : null;
                    if (box) {
                        box.appendChild(fs);
                    }
                }
                moveSelect.value = "";
                serialize();
                pushHistory();
                openDetail(pathOf(fs), false);
            }
        });

        // Selection follows the operator: a click or a focus
        // inside a card selects it and scrolls the preview
        // to the same block.
        list.addEventListener("click", (event) => {
            const fs = event.target.closest("fieldset[data-block-type]");
            if (fs) {
                selectBlock(pathOf(fs), true, false);
            }
        });
        list.addEventListener("focusin", (event) => {
            const fs = event.target.closest("fieldset[data-block-type]");
            if (fs) {
                selectBlock(pathOf(fs), false, false);
            }
        });

        // --- drag and drop -------------------------------------------------
        // Only the handle arms dragging, so text selection
        // and the fields stay usable; the up/down buttons
        // remain the fallback for keyboard and touch.
        let dragCard = null;
        const clearDropMarks = () => {
            list
                .querySelectorAll(".pb-drop-before, .pb-drop-after")
                .forEach((el) => el.classList.remove("pb-drop-before", "pb-drop-after"));
        };
        list.addEventListener("mousedown", (event) => {
            const handle = event.target.closest("[data-pb-drag]");
            if (handle) {
                handle.closest("fieldset[data-block-type]").draggable = true;
            }
        });
        document.addEventListener("mouseup", () => {
            if (!dragCard) {
                allFieldsets().forEach((fs) => {
                    fs.draggable = false;
                });
            }
        });
        list.addEventListener("dragstart", (event) => {
            const fs = event.target.closest("fieldset[data-block-type]");
            if (!fs || !fs.draggable) {
                return;
            }
            dragCard = fs;
            fs.classList.add("pb-dragging");
            event.dataTransfer.effectAllowed = "move";
            try {
                event.dataTransfer.setData("text/plain", "pb-block");
            } catch (ignored) {
                // Some engines demand a data payload, some
                // refuse one; either way the drag proceeds.
            }
        });
        list.addEventListener("dragover", (event) => {
            if (!dragCard) {
                return;
            }
            event.preventDefault();
            event.dataTransfer.dropEffect = "move";
            clearDropMarks();
            const fs = event.target.closest("fieldset[data-block-type]");
            if (!fs || fs === dragCard) {
                return;
            }
            if (fs.parentNode !== dragCard.parentNode) {
                return; // same-level drag only: no cross-level drops
            }
            const rect = fs.getBoundingClientRect();
            const after = event.clientY - rect.top > rect.height / 2;
            fs.classList.add(after ? "pb-drop-after" : "pb-drop-before");
        });
        list.addEventListener("drop", (event) => {
            if (!dragCard) {
                return;
            }
            event.preventDefault();
            const fs = event.target.closest("fieldset[data-block-type]");
            let moved = false;
            if (fs && fs !== dragCard && fs.parentNode === dragCard.parentNode) {
                const rect = fs.getBoundingClientRect();
                const after = event.clientY - rect.top > rect.height / 2;
                if (after) {
                    fs.parentNode.insertBefore(dragCard, fs.nextSibling);
                } else {
                    fs.parentNode.insertBefore(dragCard, fs);
                }
                moved = true;
            }
            if (moved) {
                serialize();
                pushHistory();
                selectBlock(pathOf(dragCard), true, false);
            }
        });
        list.addEventListener("dragend", () => {
            if (dragCard) {
                dragCard.classList.remove("pb-dragging");
                dragCard.draggable = false;
                dragCard = null;
            }
            clearDropMarks();
        });

        applyView();
        serialize();
        pushHistory();
        refreshPreview();
    });
    initEditors();
    // A multipart error answer swapped into the document
    // (the blog post form) carries a fresh editor whose
    // scripts never ran: initialise it like a page load.
    document.addEventListener("admin:document-swapped", initEditors);
})();

// Page template unassign (CMS_SPEC §10): the notice's
// 解除 button clears the form's template select and
// submits the same form — unassigning is an ordinary
// save of the page with no template, so the ticket,
// validation and revision snapshot all apply as usual.
document.addEventListener("click", (event) => {
    const button = event.target.closest("[data-pb-unassign-template]");
    if (!button) {
        return;
    }
    const form = button.closest("form");
    if (!form) {
        return;
    }
    const select = form.querySelector('select[name="template_id"]');
    if (select) {
        select.value = "";
    }
    form.requestSubmit();
});

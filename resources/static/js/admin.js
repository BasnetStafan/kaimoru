// Back office interactions (vanilla JS, like every script in
// this app): the machinery every admin page shares. Jobs:
// native confirmations for destructive admin actions,
// multiple-click proofing for form posts, the multipart
// import forms' header-token submit, the shared
// unsaved-changes guard for editor forms, the
// change-detecting confirmation snapshots, the sidebar
// collapse and menu search, the account form's role
// toggle, the searchable combobox, and the code fields.
// The area machinery lives in its own file, loaded after
// this one and only on its pages: admin_products.js
// (product forms and list), admin_sales.js (coupon and
// order forms), admin_content.js (the block editor and
// the content, post, home-content and menu editors) and
// admin_mail.js (campaign and notification editors).

// Native confirmation dialogs, wired by form action/class the
// same way app.js wires the storefront's confirmations: the
// browser's own dialog keeps the pattern script-light and
// impossible to half-dismiss.
document.addEventListener("submit", (event) => {
    const form = event.target;
    const confirmations = [
        [".admin-logout-form", "ログアウトしますか？"],
        [".review-delete-form", "レビューを削除しますか？"],
        [".segment-delete-form", "このセグメントを削除しますか？定義のみが削除され、会員データには影響しません"],
        [".api-key-revoke-form", "このAPIキーを無効化しますか？このキーを使っているクライアントは接続できなくなります"],
        [".notice-delete-form", "このお知らせを削除しますか？"],
        [".category-delete-form", "このカテゴリーを削除しますか？"],
        [".tag-delete-form", "このタグを削除しますか？商品からも外れます"],
        [".content-page-delete-form", "このページを削除しますか？"],
        [".post-delete-form", "この記事を削除しますか？"],
        [".post-revision-restore-form", "この版の内容に戻しますか？現在の内容は版として保存されます"],
        [".post-category-delete-form", "このカテゴリを削除しますか？記事はカテゴリなしになります"],
        [".mail-template-delete-form", "このテンプレートを削除しますか？"],
        [".content-revision-restore-form", "この版の内容に戻しますか？現在の内容は版として保存されます"],
        [".admin-unarchive-form", "この商品のアーカイブを解除しますか？下書きとして戻ります"],
        [".admin-cancel-form", "この注文をキャンセルしますか？商品の在庫が自動で戻ります。"],
        [".campaign-test-form", "テスト送信しますか？保存されている内容が、管理者のメールアドレス宛てに送信されます。"],
        [".notification-test-form", "テスト送信しますか？保存されている内容が、管理者のメールアドレス宛てに送信されます。"],
        [".notification-reset-form", "初期値に戻しますか？保存した文面は破棄されます。"],
        [".coupon-activate-form", "このクーポンを有効化しますか？"],
        [".csv-import-apply-form", "この内容で取り込みますか？"],
        [".csv-import-discard-form", "この取込を破棄しますか？アップロードしたCSVは取り込まれません"],
        [".tax-rate-form", "この税率を登録しますか？発効日以降の注文に適用されます。"],
        [".admin-shipping-resend-form", "発送メールをお客様へ再送信しますか？"],
        [".holiday-delete-form", "この休業日を削除しますか？"],
        [".scenario-disable-form", "このシナリオを無効にしますか？配信中のステップメールは送信されなくなります。"],
        [".review-hide-form", "このレビューを非表示にしますか？"],
    ];
    for (const [selector, message] of confirmations) {
        if (form.matches(selector) && !window.confirm(message)) {
            event.preventDefault();
            return;
        }
    }
    if (form.matches(".admin-archive-form")
        && !window.confirm("この商品をアーカイブしますか？店舗には表示されなくなります")) {
        event.preventDefault();
        return;
    }
    // A refund moves real money through KOMOJU and cannot be
    // undone from this screen, so it confirms like the other
    // destructive actions — naming the amount when one was
    // typed (an empty field refunds whatever balance remains).
    if (form.matches(".admin-refund-form")) {
        const amount = form.querySelector("[name=amount_yen]");
        const raw = amount ? amount.value.trim() : "";
        const message = raw
            ? `この注文を ${raw} 円で返金しますか？返金はKOMOJUを通じて行われます。`
            : "この注文を返金しますか？金額が空欄のため、残り全額が返金されます。返金はKOMOJUを通じて行われます。";
        if (!window.confirm(message)) {
            event.preventDefault();
            return;
        }
    }
    // Order status: only the shipped transition reaches
    // outside the shop — it sends the customer the shipping
    // mail and stamps the carrier/tracking — so only it
    // confirms; the internal moves stay one-click.
    if (form.matches(".admin-status-form")) {
        const status = form.querySelector("[name=status]");
        if (status && status.value === "shipped"
            && !window.confirm("発送済みに変更しますか？お客様へ発送メールが送信されます。")) {
            event.preventDefault();
            return;
        }
    }
    // Change-detecting confirmations: the product form and
    // the staff form confirm only when the fields carrying
    // money or access actually changed against the snapshot
    // taken when the page rendered (further below), so
    // routine edits — a description fix, a name typo — stay
    // friction-free.
    if (form.matches("#admin-product-form")) {
        const before = moneySnapshots.get(form);
        if (before !== undefined && moneySignature(form) !== before
            && !window.confirm("価格・セール価格・在庫のいずれかが変更されています。保存すると店舗に反映されます。よろしいですか？")) {
            event.preventDefault();
            return;
        }
    }
    if (form.matches("[data-role-form]")) {
        const before = roleSnapshots.get(form);
        if (before !== undefined && roleSignature(form) !== before) {
            const deactivating = before.split("|")[1] === "active"
                && roleSignature(form).split("|")[1] !== "active";
            const message = deactivating
                ? "この管理者を無効化しますか？ログインできなくなります。"
                : "この管理者の役割を変更しますか？";
            if (!window.confirm(message)) {
                event.preventDefault();
                return;
            }
        }
    }
    // The bulk bar's archive button carries its own confirm;
    // it is a submit button inside the bulk form, so it is
    // checked on click rather than on submit.
});

// Multiple-click proofing for form posts, the same rule
// app.js applies on the storefront: the first submit marks
// the form and a repeat submit while the browser is still
// working on the first is stopped outright; the submit
// buttons disable a tick later, after the form's data is
// built, so the clicked button's own name/value (the bulk
// bar's action, for one) still reaches the server. This
// listener is registered after the confirmation listener
// above and skips any submit that was already cancelled,
// so declining a confirmation dialog never marks or
// disables a form. Only buttons this guard disabled are
// marked, so a control the server rendered disabled keeps
// its state.
document.addEventListener("submit", (event) => {
    const form = event.target;
    if (!form || form.tagName !== "FORM") {
        return;
    }
    if (event.defaultPrevented) {
        return;
    }
    if (form.dataset.submitting === "1") {
        event.preventDefault();
        return;
    }
    form.dataset.submitting = "1";
    setTimeout(() => {
        form.querySelectorAll("button[type=submit], input[type=submit]").forEach((b) => {
            if (!b.disabled) {
                b.dataset.guardDisabled = "1";
                b.disabled = true;
            }
        });
    }, 0);
});

// A page restored from the back/forward cache keeps its
// DOM, marks included: clear the guard's state so nothing
// restored from history sits disabled.
window.addEventListener("pageshow", (event) => {
    if (!event.persisted) {
        return;
    }
    document.querySelectorAll("form[data-submitting]").forEach((form) => {
        delete form.dataset.submitting;
    });
    document.querySelectorAll("[data-guard-disabled]").forEach((b) => {
        delete b.dataset.guardDisabled;
        b.disabled = false;
    });
});

// Multipart form posts — the CSV imports and the orders
// tracking import — cannot ride a native submit: the CSRF
// middleware never reads a token out of a multipart body
// (its form-body buffer is far smaller than an upload), so
// the injected csrf_token field goes unseen and the post is
// refused as不正なリクエスト. Uploads carry the token in
// the x-csrf-token header instead — the contract the
// product image upload already uses — so these forms are
// sent with fetch and the browser then follows the answer
// exactly as it would have followed the native post: a
// redirect is navigated to, and a rendered page (the
// tracking import's result) replaces this document. The
// multiple-click guard above has already marked the form
// and disabled its buttons by the time this runs; a network
// failure hands both back so the admin can retry.
document.addEventListener("submit", (event) => {
    const form = event.target;
    if (!form || form.tagName !== "FORM") {
        return;
    }
    if ((form.getAttribute("enctype") || "").toLowerCase() !== "multipart/form-data") {
        return;
    }
    if (event.defaultPrevented) {
        return;
    }
    event.preventDefault();
    const tokenInput = form.querySelector('input[name="csrf_token"]');
    fetch(form.action, {
        method: "POST",
        headers: { "x-csrf-token": tokenInput ? tokenInput.value : "" },
        body: new FormData(form),
    })
        .then(async (response) => {
            if (response.redirected) {
                window.location.href = response.url;
                return;
            }
            // A rendered answer (the tracking import's
            // result page): swap the document's contents
            // in place. document.write is not an option —
            // re-parsing would load this script again and
            // its top-level declarations would collide
            // with the running copy — while a parsed swap
            // keeps this document (and with it the
            // delegated listeners above) alive; the answer
            // pages are static reports that lose nothing
            // by not re-running page scripts.
            const html = await response.text();
            const doc = new DOMParser().parseFromString(html, "text/html");
            document.title = doc.title;
            document.documentElement.innerHTML = doc.documentElement.innerHTML;
            window.scrollTo(0, 0);
            // The swapped markup's own scripts never run,
            // so page modules that bind on load (the block
            // editor) announce themselves ready to be
            // re-initialised on the new document.
            document.dispatchEvent(new Event("admin:document-swapped"));
        })
        .catch(() => {
            delete form.dataset.submitting;
            form.querySelectorAll("[data-guard-disabled]").forEach((b) => {
                delete b.dataset.guardDisabled;
                b.disabled = false;
            });
        });
});

// Unsaved-changes warning, shared by every editor form that
// opts in with data-unsaved-guard (product, top page, menus,
// shop settings): leaving with unsaved edits asks first, and
// the note beside the save button lights up so the state is
// visible before any leave attempt. Submitting clears the
// flag (the global multiple-click guard owns the in-flight
// state), and a read-only (archived) form never warns —
// nothing on it can change.
(() => {
    document.querySelectorAll("form[data-unsaved-guard]").forEach((form) => {
        if (form.querySelector("fieldset[data-readonly]")) return;
        const note = form.querySelector("[data-unsaved-note]");
        let dirty = false;
        let submitting = false;
        const mark = () => {
            dirty = true;
            if (note) note.hidden = false;
        };
        const markUnlessSearch = (event) => {
            if (event.target.closest("[data-combobox-input], [data-tag-search]")) {
                return;
            }
            mark();
        };
        form.addEventListener("input", markUnlessSearch);
        form.addEventListener("change", mark);
        form.addEventListener("submit", () => {
            submitting = true;
        });
        window.addEventListener("beforeunload", (event) => {
            if (dirty && !submitting) {
                event.preventDefault();
            }
        });
    });
})();

// Section quick-nav (P2-4): the chips above a long form
// jump to their section and expand it first — a native
// anchor jump alone lands on a collapsed section whose
// position then shifts as it opens.
(() => {
    document.querySelectorAll(".admin-form-nav a[href^='#']").forEach((link) => {
        link.addEventListener("click", (event) => {
            const target = document.querySelector(link.getAttribute("href"));
            if (!target) return;
            event.preventDefault();
            if (target.tagName === "DETAILS") target.open = true;
            target.scrollIntoView({ block: "start" });
            history.replaceState(null, "", link.getAttribute("href"));
        });
    });
})();

// Snapshots for the change-detecting confirmations above:
// what the money-bearing fields of the product edit form
// and the access-bearing fields of the staff edit form
// held when the page rendered. Taken here — after the
// variant editor has built its grid — so the combo fields
// exist. The create forms are skipped: the product edit
// form is the one carrying the staleness `expected`
// field, and the staff edit form is the one posting to a
// numbered admin URL; a create has nothing to change
// against.
const moneySnapshots = new WeakMap();
const roleSnapshots = new WeakMap();

// The product form's money signature: the price fields,
// the sale window, and every combo's price and stock
// values, in DOM order.
function moneySignature(form) {
    const parts = [];
    form.querySelectorAll(
        "[name=price_yen], [name=price_excl_yen], [name=sale_price_yen], "
        + "[name=sale_starts_at], [name=sale_ends_at], "
        + "[name^=combo_price], [name^=combo_stock], [name^=combo_incoming]",
    ).forEach((el) => parts.push(el.value));
    return parts.join("|");
}

// The staff form's access signature: the checked role
// and active-state radio values, joined as "role|active".
function roleSignature(form) {
    const checked = (name) => {
        const el = form.querySelector(`[name=${name}]:checked`);
        return el ? el.value : "";
    };
    return `${checked("role")}|${checked("is_active")}`;
}

document.querySelectorAll("form[data-role-form]").forEach((form) => {
    if (/\/admin\/admins\/\d+$/.test(form.action)) {
        roleSnapshots.set(form, roleSignature(form));
    }
});

// Sidebar collapse: the toggle hides the whole sidebar for a
// wider work area and the floating corner button brings it
// back; the choice persists per browser. Without a stored
// choice the default depends on the width: open on desktop,
// closed at tablet width and below (defect D2 — stacked full
// width there, the sidebar otherwise fills the entire first
// screen before any page content). The first toggle stores
// the operator's choice, and the stored choice always wins.
(() => {
    const sidebar = document.querySelector("[data-admin-sidebar]");
    if (!sidebar) {
        return;
    }
    const buttons = document.querySelectorAll("[data-nav-toggle]");
    const KEY = "admin-sidebar-collapsed";
    const apply = (collapsed) => {
        sidebar.classList.toggle("is-collapsed", collapsed);
        buttons.forEach((button) => {
            if (button.classList.contains("admin-nav-open")) {
                button.hidden = !collapsed;
            }
            if (button.classList.contains("admin-nav-toggle")) {
                button.setAttribute("aria-expanded", collapsed ? "false" : "true");
                button.textContent = collapsed ? "メニューを開く" : "メニューを閉じる";
            }
        });
    };
    let stored = null;
    try {
        stored = window.localStorage.getItem(KEY);
    } catch (error) {
        stored = null;
    }
    let collapsed = stored !== null
        ? stored === "1"
        : window.matchMedia("(max-width: 1024px)").matches;
    apply(collapsed);
    buttons.forEach((button) => {
        button.addEventListener("click", () => {
            collapsed = !collapsed;
            try {
                window.localStorage.setItem(KEY, collapsed ? "1" : "0");
            } catch (error) {
                // Persistence is a nicety; the toggle still works.
            }
            apply(collapsed);
        });
    });
})();

// Account form role toggle: the permission checkboxes apply
// to staff only, so the block hides while the owner role is
// chosen. Presentation only - the server stores no
// permissions for an owner either way.
(() => {
    document.querySelectorAll("[data-role-form]").forEach((form) => {
        const block = form.querySelector("[data-role-permissions]");
        if (!block) {
            return;
        }
        const sync = () => {
            const chosen = form.querySelector("input[name='role']:checked");
            block.hidden = !chosen || chosen.value !== "staff";
        };
        form.querySelectorAll("input[name='role']").forEach((radio) => {
            radio.addEventListener("change", sync);
        });
        sync();
    });
})();

// Sidebar menu search: typing in the box above the nav narrows
// the menu to the entries that match, by the Japanese label or
// by the English value (the link's path under /admin/, such as
// "products" or "settings/shop"), so the menu is searchable in
// both languages. A group heading stays while any of its
// entries match, and a heading that itself matches keeps its
// whole group. The filter only hides rows in the rendered
// page; the served markup and every link stay exactly as they
// are. Escape clears the box.
(() => {
    const input = document.querySelector("[data-nav-search]");
    const nav = document.querySelector(".admin-nav");
    if (!input || !nav) {
        return;
    }
    const empty = nav.querySelector("[data-nav-empty]");
    const entries = Array.from(nav.children);
    // The English value of a link: its path under /admin/.
    const linkValue = (el) =>
        (el.getAttribute("href") || "").toLowerCase().replace(/^\/admin\/?/, "");
    const apply = () => {
        const query = input.value.trim().toLowerCase();
        if (!query) {
            entries.forEach((el) => el.classList.remove("is-search-hidden"));
            if (empty) {
                empty.hidden = true;
            }
            return;
        }
        let anyVisible = false;
        let groupMatches = false;
        entries.forEach((el) => {
            if (el.classList.contains("admin-nav-heading")) {
                groupMatches = el.textContent.toLowerCase().includes(query);
                return;
            }
            if (el.tagName !== "A") {
                return;
            }
            const show =
                groupMatches ||
                el.textContent.toLowerCase().includes(query) ||
                linkValue(el).includes(query);
            el.classList.toggle("is-search-hidden", !show);
            if (show) {
                anyVisible = true;
            }
        });
        // A heading stays only while a following entry, up to
        // the next heading, is visible.
        let heading = null;
        let headingHasVisible = false;
        const settleHeading = () => {
            if (heading) {
                heading.classList.toggle("is-search-hidden", !headingHasVisible);
            }
        };
        entries.forEach((el) => {
            if (el.classList.contains("admin-nav-heading")) {
                settleHeading();
                heading = el;
                headingHasVisible = false;
                return;
            }
            if (el.tagName === "A" && !el.classList.contains("is-search-hidden")) {
                headingHasVisible = true;
            }
        });
        settleHeading();
        if (empty) {
            empty.hidden = anyVisible;
        }
    };
    input.addEventListener("input", apply);
    input.addEventListener("keydown", (event) => {
        if (event.key === "Escape") {
            input.value = "";
            apply();
        }
    });
})();

// Searchable combobox: a text input paired with the form's
// own select, for pickers whose option list can grow long
// (the coupon form's product and variant targets first).
// The operator can type to filter, or open the list and
// pick; the select keeps the posted name and value, so the
// server contract is unchanged, and it stays visible until
// this script enhances the wrapper. Typing clears the
// posted value until an option is picked, so a half-typed
// search can never submit a stale id. A select carrying
// data-parent-select filters its options to the parent
// select's current value (variants under their product).
(() => {
    const closeAll = (except) => {
        document.querySelectorAll("[data-combobox].is-open").forEach((wrap) => {
            if (wrap !== except && wrap._comboboxClose) {
                wrap._comboboxClose();
            }
        });
    };
    document.addEventListener("click", (event) => {
        document.querySelectorAll("[data-combobox].is-open").forEach((wrap) => {
            if (!wrap.contains(event.target) && wrap._comboboxClose) {
                wrap._comboboxClose();
            }
        });
    });
    document.querySelectorAll("[data-combobox]").forEach((wrap) => {
        const input = wrap.querySelector("[data-combobox-input]");
        const select = wrap.querySelector("[data-combobox-select]");
        const toggle = wrap.querySelector("[data-combobox-toggle]");
        if (!input || !select) {
            return;
        }
        const form = wrap.closest("form");
        const parentSelect = select.dataset.parentSelect && form
            ? form.querySelector(`select[name="${select.dataset.parentSelect}"]`)
            : null;
        wrap.classList.add("is-enhanced");
        const list = document.createElement("ul");
        list.className = "admin-combobox-list";
        list.hidden = true;
        list.setAttribute("role", "listbox");
        wrap.appendChild(list);
        input.setAttribute("role", "combobox");
        input.setAttribute("aria-haspopup", "listbox");
        input.setAttribute("aria-expanded", "false");
        let query = "";
        let activeBtn = null;
        let committedValue = select.value;
        const options = () => Array.from(select.options).map((opt) => ({
            value: opt.value,
            label: opt.textContent.trim(),
            parent: opt.dataset.parentId || "",
            disabled: opt.disabled,
            searchText: (opt.textContent.trim() + " " + opt.value).toLowerCase(),
        }));
        const selectedOption = () => options().find((o) => o.value !== "" && o.value === select.value) || null;
        const syncInput = () => {
            const chosen = selectedOption();
            input.value = chosen ? chosen.label : "";
        };
        const syncEnabled = () => {
            input.disabled = select.disabled;
            if (toggle) {
                toggle.disabled = select.disabled;
            }
            if (select.disabled && !list.hidden) {
                close();
            }
        };
        new MutationObserver(syncEnabled).observe(select, {
            attributes: true,
            attributeFilter: ["disabled"],
        });
        const render = () => {
            const q = query.trim().toLowerCase();
            const parentValue = parentSelect ? parentSelect.value : "";
            const items = options().filter((o) => {
                if (parentValue && o.value !== "" && o.parent !== parentValue) {
                    return false;
                }
                return !q || o.searchText.includes(q);
            });
            list.innerHTML = "";
            activeBtn = null;
            if (!items.length) {
                const li = document.createElement("li");
                li.className = "admin-combobox-empty";
                li.textContent = "該当する項目がありません";
                list.appendChild(li);
                return;
            }
            items.forEach((o) => {
                const li = document.createElement("li");
                const btn = document.createElement("button");
                btn.type = "button";
                btn.className = "admin-combobox-option";
                btn.textContent = o.label;
                btn.dataset.value = o.value;
                btn.setAttribute("role", "option");
                btn.setAttribute("aria-selected", o.value !== "" && o.value === select.value ? "true" : "false");
                btn.disabled = o.disabled;
                btn.addEventListener("mousedown", (event) => {
                    event.preventDefault();
                    choose(o);
                });
                li.appendChild(btn);
                list.appendChild(li);
            });
        };
        const open = () => {
            if (select.disabled) {
                return;
            }
            closeAll(wrap);
            render();
            list.hidden = false;
            wrap.classList.add("is-open");
            input.setAttribute("aria-expanded", "true");
        };
        const close = (restore = true) => {
            list.hidden = true;
            wrap.classList.remove("is-open");
            input.setAttribute("aria-expanded", "false");
            query = "";
            // A search that was abandoned mid-typing restores
            // the committed selection; clearing a field is
            // done by picking its blank option, never by
            // half-typing and walking away.
            if (restore && select.value !== committedValue) {
                select.value = committedValue;
                notifyDependents();
            }
            syncInput();
        };
        wrap._comboboxClose = close;
        const choose = (o) => {
            select.value = o.value;
            committedValue = o.value;
            select.dispatchEvent(new Event("change", { bubbles: true }));
            query = "";
            syncInput();
            close(false);
            input.focus();
        };
        const refresh = () => {
            const parentValue = parentSelect ? parentSelect.value : "";
            const chosen = selectedOption();
            if (parentValue && chosen && chosen.parent !== parentValue) {
                select.value = "";
                select.dispatchEvent(new Event("change", { bubbles: true }));
            }
            committedValue = select.value;
            query = "";
            syncInput();
            if (!list.hidden) {
                render();
            }
        };
        if (parentSelect) {
            parentSelect.addEventListener("change", refresh);
            (parentSelect._comboboxDependents ||= []).push(refresh);
        }
        const notifyDependents = () => {
            (select._comboboxDependents || []).forEach((fn) => fn());
        };
        select.addEventListener("change", syncInput);
        input.addEventListener("focus", open);
        input.addEventListener("click", open);
        input.addEventListener("input", () => {
            if (select.value !== "") {
                select.value = "";
                notifyDependents();
            }
            query = input.value;
            open();
        });
        input.addEventListener("keydown", (event) => {
            const buttons = Array.from(list.querySelectorAll(".admin-combobox-option:not(:disabled)"));
            if (event.key === "ArrowDown" || event.key === "ArrowUp") {
                event.preventDefault();
                if (list.hidden) {
                    open();
                }
                if (!buttons.length) {
                    return;
                }
                let index = buttons.indexOf(activeBtn);
                index = event.key === "ArrowDown"
                    ? Math.min(index + 1, buttons.length - 1)
                    : Math.max(index - 1, 0);
                if (activeBtn) {
                    activeBtn.classList.remove("is-active");
                }
                activeBtn = buttons[index];
                activeBtn.classList.add("is-active");
                activeBtn.scrollIntoView({ block: "nearest" });
            } else if (event.key === "Enter") {
                if (!list.hidden) {
                    const target = activeBtn || buttons[0];
                    if (target) {
                        event.preventDefault();
                        const found = options().find((o) => o.value === target.dataset.value);
                        if (found) {
                            choose(found);
                        }
                    }
                }
            } else if (event.key === "Escape") {
                if (!list.hidden) {
                    event.preventDefault();
                    close();
                }
            }
        });
        input.addEventListener("blur", () => {
            setTimeout(() => {
                if (!list.hidden) {
                    close();
                }
            }, 120);
        });
        if (toggle) {
            toggle.addEventListener("click", () => {
                if (list.hidden) {
                    input.focus();
                    open();
                } else {
                    close();
                }
            });
        }
        syncEnabled();
        syncInput();
    });
})();

// Code fields (CMS_SPEC §10): a textarea marked
// `data-code-field` — the HTML block's field in the
// page builder and the per-item custom CSS fields —
// gets the code-editing treatment from this one module:
// a monospace face (CSS), a live character count
// against the `data-code-max` cap the server enforces,
// and, where the markup carries a gutter element, line
// numbers that track the text. The textarea's value is
// the single source of truth: the gutter and the count
// are display-only, recomputed from the value, and
// never read back into any serialisation.
//
// Tab is the indent key inside these fields only (two
// spaces; whole selected lines indent and outdent
// together). Every other field keeps the browser's
// focus order, and Escape blurs out of a code field,
// so the keyboard can always leave. A programmatic
// indent dispatches the same `input` event a keystroke
// would, so the forms' preview, history and
// unsaved-changes paths react identically.
function refreshCodeField(textarea) {
    const wrap = textarea.closest("[data-code-wrap]");
    const gutter = wrap ? wrap.querySelector("[data-code-gutter]") : null;
    if (gutter) {
        const lines = textarea.value.split("\n").length;
        if (gutter.dataset.lines !== String(lines)) {
            const numbers = [];
            for (let i = 1; i <= lines; i += 1) {
                numbers.push(i);
            }
            gutter.textContent = numbers.join("\n");
            gutter.dataset.lines = String(lines);
        }
        gutter.scrollTop = textarea.scrollTop;
    }
    const holder = textarea.closest(".pb-editor-field, label");
    const count = holder ? holder.querySelector("[data-code-count]") : null;
    if (count) {
        const max = parseInt(textarea.dataset.codeMax || "0", 10);
        // The server cap counts characters (Unicode
        // scalars), not UTF-16 units — count the same
        // way so the number never disagrees with it.
        const len = Array.from(textarea.value).length;
        count.textContent =
            len.toLocaleString("ja-JP") +
            (max > 0 ? " / " + max.toLocaleString("ja-JP") + " 文字" : "");
        count.classList.toggle("is-over", max > 0 && len > max);
    }
}

function refreshCodeFieldsIn(scope) {
    if (!scope || !scope.querySelectorAll) {
        return;
    }
    if (scope.matches && scope.matches("textarea[data-code-field]")) {
        refreshCodeField(scope);
    }
    scope
        .querySelectorAll("textarea[data-code-field]")
        .forEach(refreshCodeField);
}

function indentCodeField(textarea, outdent) {
    const value = textarea.value;
    const start = textarea.selectionStart;
    const end = textarea.selectionEnd;
    if (!outdent && start === end) {
        textarea.setRangeText("  ", start, end, "end");
        return;
    }
    // Line-wise: the touched lines indent or outdent
    // together; a selection ending exactly at a line
    // start leaves that last line alone.
    const lineStart = value.lastIndexOf("\n", start - 1) + 1;
    let lineEnd = end;
    if (lineEnd > lineStart && value[lineEnd - 1] === "\n") {
        lineEnd -= 1;
    }
    const stop = value.indexOf("\n", lineEnd);
    const blockEnd = stop === -1 ? value.length : stop;
    let firstDelta = 0;
    let totalDelta = 0;
    const mapped = value
        .slice(lineStart, blockEnd)
        .split("\n")
        .map((line, i) => {
            if (outdent) {
                const match = line.match(/^ {1,2}|^\t/);
                const removed = match ? match[0].length : 0;
                if (i === 0) {
                    firstDelta = -removed;
                }
                totalDelta -= removed;
                return line.slice(removed);
            }
            if (i === 0) {
                firstDelta = 2;
            }
            totalDelta += 2;
            return "  " + line;
        });
    textarea.setRangeText(mapped.join("\n"), lineStart, blockEnd, "end");
    const newStart = Math.max(lineStart, start + firstDelta);
    const newEnd = Math.max(newStart, end + totalDelta);
    textarea.setSelectionRange(newStart, newEnd);
}

(() => {
    const isCodeField = (el) =>
        Boolean(el && el.matches && el.matches("textarea[data-code-field]"));
    document.addEventListener("input", (event) => {
        if (isCodeField(event.target)) {
            refreshCodeField(event.target);
        }
    });
    // Scroll does not bubble, but the capture phase
    // still sees every element's scroll: keep an open
    // gutter level with its textarea.
    document.addEventListener(
        "scroll",
        (event) => {
            if (isCodeField(event.target)) {
                const wrap = event.target.closest("[data-code-wrap]");
                const gutter = wrap
                    ? wrap.querySelector("[data-code-gutter]")
                    : null;
                if (gutter) {
                    gutter.scrollTop = event.target.scrollTop;
                }
            }
        },
        true
    );
    document.addEventListener("keydown", (event) => {
        if (!isCodeField(event.target) || event.isComposing) {
            return;
        }
        if (event.key === "Escape") {
            // Tab is captured below, so Escape is the
            // keyboard's way out of a code field. It is
            // handled here, ahead of the workspace's own
            // Escape (the full-screen exit): the first
            // press leaves the field, the next press
            // leaves full-screen.
            event.target.blur();
            event.stopImmediatePropagation();
            return;
        }
        if (event.key !== "Tab") {
            return;
        }
        event.preventDefault();
        indentCodeField(event.target, event.shiftKey);
        // The forms react to `input` (preview, history,
        // the unsaved-changes guard) — an indent is an
        // edit like any keystroke.
        event.target.dispatchEvent(new Event("input", { bubbles: true }));
    });
    window.addEventListener("resize", () => refreshCodeFieldsIn(document));
    refreshCodeFieldsIn(document);
})();

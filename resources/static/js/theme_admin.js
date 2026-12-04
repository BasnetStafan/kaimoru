// Theme admin script (internal themes design record Phase 3): loaded
// ONLY by the theme admin pages (the layout includes it
// when the view sets theme_admin_js — the blocks.css
// conditional-loading pattern, applied to a script).
// It owns the themes surface's behaviour so admin.js
// carries no themes code: the confirm prompts on
// destructive theme forms, and the editor's preview
// wiring (device width toggle + the product picker).
(function () {
    "use strict";

    // The file editor's code field (P1-4): syntax
    // highlighting painted under the textarea, and the
    // save button gated on the field being dirty. The
    // highlighter is hand-rolled and in-house — no library
    // is loaded, so the admin keeps its script-src 'self'
    // posture — and the textarea stays the single source
    // of truth: the highlighted layer is display-only,
    // aria-hidden, and rebuilt from the value on every
    // input, exactly like the gutter and the count.
    var field = document.querySelector("textarea[data-code-field]");
    if (!field) {
        return;
    }
    var wrap = field.closest("[data-code-wrap]");
    var form = field.closest("form");

    // Save stays disabled until the content differs from
    // what was served; the unsaved-changes note and the
    // leave guard live in admin.js and keep working off
    // the same input events.
    var saveButton = form
        ? form.querySelector(".admin-form-actions button[type='submit']")
        : null;
    var initial = field.value;
    var syncSave = function () {
        if (saveButton) {
            saveButton.disabled = field.value === initial;
        }
    };
    field.addEventListener("input", syncSave);
    syncSave();

    if (!wrap) {
        return;
    }
    var lang = wrap.getAttribute("data-code-lang") || "";

    var esc = function (text) {
        return text
            .replace(/&/g, "&amp;")
            .replace(/</g, "&lt;")
            .replace(/>/g, "&gt;");
    };
    var span = function (cls, text) {
        return '<span class="' + cls + '">' + esc(text) + "</span>";
    };

    // Each scanner walks the source once and returns
    // highlighted HTML; anything it does not recognise is
    // emitted escaped and plain, and an unterminated
    // string or comment simply runs to the end of the
    // file — the layer is cosmetic, never a parser.
    var KEYWORDS = ("var let const function return if else for while do break continue "
        + "new delete typeof instanceof in of class extends switch case default try catch "
        + "finally throw async await yield static get set this null true false undefined").split(" ");

    function scanJs(src) {
        var out = "";
        var i = 0;
        var n = src.length;
        while (i < n) {
            var c = src[i];
            var two = src.substr(i, 2);
            if (two === "//") {
                var eol = src.indexOf("\n", i);
                if (eol === -1) eol = n;
                out += span("tok-com", src.slice(i, eol));
                i = eol;
            } else if (two === "/*") {
                var end = src.indexOf("*/", i + 2);
                end = end === -1 ? n : end + 2;
                out += span("tok-com", src.slice(i, end));
                i = end;
            } else if (c === "'" || c === '"' || c === "`") {
                var j = i + 1;
                while (j < n) {
                    if (src[j] === "\\") { j += 2; continue; }
                    if (src[j] === c) { j += 1; break; }
                    if (c !== "`" && src[j] === "\n") { break; }
                    j += 1;
                }
                out += span("tok-str", src.slice(i, j));
                i = j;
            } else if (/[0-9]/.test(c)) {
                var num = /^[0-9][0-9a-fA-FxX._]*/.exec(src.slice(i));
                out += span("tok-num", num[0]);
                i += num[0].length;
            } else if (/[A-Za-z_$]/.test(c)) {
                var word = /^[A-Za-z_$][A-Za-z0-9_$]*/.exec(src.slice(i));
                out += KEYWORDS.indexOf(word[0]) !== -1 ? span("tok-kw", word[0]) : esc(word[0]);
                i += word[0].length;
            } else {
                out += esc(c);
                i += 1;
            }
        }
        return out;
    }

    function scanJson(src) {
        var out = "";
        var i = 0;
        var n = src.length;
        while (i < n) {
            var c = src[i];
            if (c === '"') {
                var j = i + 1;
                while (j < n) {
                    if (src[j] === "\\") { j += 2; continue; }
                    if (src[j] === '"') { j += 1; break; }
                    j += 1;
                }
                var k = j;
                while (k < n && /\s/.test(src[k])) { k += 1; }
                out += span(src[k] === ":" ? "tok-attr" : "tok-str", src.slice(i, j));
                i = j;
            } else if (/[0-9-]/.test(c)) {
                var num = /^-?[0-9][0-9.eE+-]*/.exec(src.slice(i));
                out += span("tok-num", num[0]);
                i += num[0].length;
            } else if (src.substr(i, 4) === "true" || src.substr(i, 5) === "false" || src.substr(i, 4) === "null") {
                var lit = /^(true|false|null)/.exec(src.slice(i));
                out += span("tok-kw", lit[0]);
                i += lit[0].length;
            } else {
                out += esc(c);
                i += 1;
            }
        }
        return out;
    }

    function scanCss(src) {
        var out = "";
        var i = 0;
        var n = src.length;
        var depth = 0;
        while (i < n) {
            var c = src[i];
            if (src.substr(i, 2) === "/*") {
                var end = src.indexOf("*/", i + 2);
                end = end === -1 ? n : end + 2;
                out += span("tok-com", src.slice(i, end));
                i = end;
            } else if (c === '"' || c === "'") {
                var j = i + 1;
                while (j < n && src[j] !== c && src[j] !== "\n") {
                    if (src[j] === "\\") { j += 1; }
                    j += 1;
                }
                if (j < n && src[j] === c) { j += 1; }
                out += span("tok-str", src.slice(i, j));
                i = j;
            } else if (c === "{") {
                depth += 1;
                out += esc(c);
                i += 1;
            } else if (c === "}") {
                depth = Math.max(0, depth - 1);
                out += esc(c);
                i += 1;
            } else if (depth > 0 && /[A-Za-z-]/.test(c)) {
                // Inside a block: a name followed by ':' is a
                // property; anything else is value text, in
                // which numbers and units light up.
                var word = /^[A-Za-z-][A-Za-z0-9-]*/.exec(src.slice(i));
                var after = i + word[0].length;
                var k = after;
                while (k < n && /[ \t]/.test(src[k])) { k += 1; }
                if (src[k] === ":") {
                    out += span("tok-prop", word[0]);
                } else {
                    out += esc(word[0]);
                }
                i = after;
            } else if (/[0-9]/.test(c)) {
                var num2 = /^[0-9][0-9.]*(px|em|rem|%|vh|vw|s|ms|fr|deg)?/.exec(src.slice(i));
                out += span("tok-num", num2[0]);
                i += num2[0].length;
            } else if (c === "@") {
                var at = /^@[A-Za-z-]+/.exec(src.slice(i));
                out += span("tok-kw", at[0]);
                i += at[0].length;
            } else {
                out += esc(c);
                i += 1;
            }
        }
        return out;
    }

    function scanHtml(src) {
        var out = "";
        var i = 0;
        var n = src.length;
        while (i < n) {
            if (src.substr(i, 4) === "<!--") {
                var end = src.indexOf("-->", i + 4);
                end = end === -1 ? n : end + 3;
                out += span("tok-com", src.slice(i, end));
                i = end;
            } else if (src[i] === "<" && /[A-Za-z/!]/.test(src[i + 1] || "")) {
                // One tag: name lit, attribute names lit,
                // quoted values as strings.
                var j = i + 1;
                var tag = "<";
                if (src[j] === "/") { tag += "/"; j += 1; }
                var name = /^[A-Za-z][A-Za-z0-9-]*/.exec(src.slice(j));
                if (name) {
                    tag += "\u0001" + name[0] + "\u0002";
                    j += name[0].length;
                } else if (src[j] === "!") {
                    tag += "!";
                    j += 1;
                }
                var rest = "";
                while (j < n && src[j] !== ">") {
                    var ch = src[j];
                    if (ch === '"' || ch === "'") {
                        var q = j + 1;
                        while (q < n && src[q] !== ch) { q += 1; }
                        if (q < n) { q += 1; }
                        rest += "\u0003" + src.slice(j, q) + "\u0004";
                        j = q;
                    } else if (/[A-Za-z-]/.test(ch)) {
                        var attr = /^[A-Za-z-][A-Za-z0-9-]*/.exec(src.slice(j));
                        rest += "\u0005" + attr[0] + "\u0006";
                        j += attr[0].length;
                    } else {
                        rest += ch;
                        j += 1;
                    }
                }
                if (j < n) { tag += rest + ">"; j += 1; } else { tag += rest; }
                out += esc(tag)
                    .replace(/\u0001([^\u0002]*)\u0002/g, '<span class="tok-tag">$1</span>')
                    .replace(/\u0003([^\u0004]*)\u0004/g, '<span class="tok-str">$1</span>')
                    .replace(/\u0005([^\u0006]*)\u0006/g, '<span class="tok-attr">$1</span>');
                i = j;
            } else {
                out += esc(src[i]);
                i += 1;
            }
        }
        return out;
    }

    var SCANNERS = { page: scanHtml, css: scanCss, js: scanJs, json: scanJson };
    var scan = SCANNERS[lang];
    if (!scan) {
        return;
    }

    var pre = document.createElement("pre");
    pre.className = "code-highlight";
    pre.setAttribute("aria-hidden", "true");
    var code = document.createElement("code");
    pre.appendChild(code);
    wrap.insertBefore(pre, field);
    wrap.classList.add("code-field--lit");

    // Copy the textarea's metrics so the layers align by
    // construction, whatever the stylesheets say.
    var syncMetrics = function () {
        var cs = window.getComputedStyle(field);
        ["fontFamily", "fontSize", "lineHeight", "letterSpacing",
         "paddingTop", "paddingRight", "paddingBottom", "paddingLeft"].forEach(function (prop) {
            pre.style[prop] = cs[prop];
        });
        pre.style.margin = "0";
    };
    var render = function () {
        var text = field.value;
        code.innerHTML = scan(text) + (text.endsWith("\n") ? " " : "");
        pre.scrollTop = field.scrollTop;
        pre.scrollLeft = field.scrollLeft;
    };
    syncMetrics();
    render();
    field.addEventListener("input", render);
    field.addEventListener("scroll", function () {
        pre.scrollTop = field.scrollTop;
        pre.scrollLeft = field.scrollLeft;
    });
    window.addEventListener("load", function () {
        syncMetrics();
        render();
    });
})();

(function () {
    "use strict";

    // Destructive theme forms (delete / restore /
    // file delete) carry data-confirm: ask first, in the
    // operator's language, and cancel the submit when
    // they decline.
    document.querySelectorAll("form[data-confirm]").forEach(function (form) {
        form.addEventListener("submit", function (event) {
            if (!window.confirm(form.getAttribute("data-confirm"))) {
                event.preventDefault();
            }
        });
    });

    // The editor preview: device toggle switches the
    // frame's width; the product picker reloads the
    // product preview with the chosen id.
    var frame = document.querySelector("[data-theme-preview]");
    if (!frame) {
        return;
    }
    var wrap = document.querySelector("[data-preview-wrap]");
    document.querySelectorAll("[data-preview-device]").forEach(function (button) {
        button.addEventListener("click", function () {
            var mobile = button.getAttribute("data-preview-device") === "mobile";
            if (wrap) {
                wrap.style.maxWidth = mobile ? "390px" : "";
            }
            document.querySelectorAll("[data-preview-device]").forEach(function (other) {
                other.setAttribute(
                    "aria-pressed",
                    other === button ? "true" : "false"
                );
            });
        });
    });
    var apply = document.querySelector("[data-preview-apply]");
    if (apply) {
        apply.addEventListener("click", function () {
            var input = document.querySelector("[data-preview-product-id]");
            var id = input ? input.value.trim() : "";
            if (!id) {
                return;
            }
            var url = new URL(frame.getAttribute("src"), window.location.origin);
            url.searchParams.set("id", id);
            frame.setAttribute("src", url.toString());
        });
    }
})();

// The customizer (internal themes design record 9.2): slot switching
// for the preview frame, colour/range control sync,
// and the debounced preview autosave — edits are held
// in the admin session through the preview-settings
// endpoint and reflected in the frame only, until the
// operator saves the draft or publishes.
(function () {
    "use strict";

    var frame = document.querySelector("[data-theme-preview]");

    // Slot switcher (customizer): point the frame at
    // the chosen slot of this theme; the product slot
    // carries the picker id.
    document.querySelectorAll("[data-preview-slot]").forEach(function (button) {
        button.addEventListener("click", function () {
            if (!frame) return;
            var slot = button.getAttribute("data-preview-slot");
            var id = button.getAttribute("data-theme-id");
            var url = "/admin/themes/" + id + "/preview/" + slot;
            if (slot === "product") {
                var input = document.querySelector("[data-preview-product-id]");
                var pid = input ? input.value.trim() : "";
                if (pid) url += "?id=" + encodeURIComponent(pid);
            }
            frame.setAttribute("src", url);
        });
    });

    // Colour pair sync: the colour input and the hex
    // text field mirror each other; only the colour
    // input submits.
    document.querySelectorAll("[data-color-for]").forEach(function (picker) {
        var id = picker.getAttribute("data-color-for");
        var hex = document.querySelector('[data-color-hex="' + id + '"]');
        if (!hex) return;
        picker.addEventListener("input", function () {
            hex.value = picker.value;
        });
        hex.addEventListener("change", function () {
            if (/^#[0-9a-fA-F]{6}$/.test(hex.value)) {
                picker.value = hex.value;
                picker.dispatchEvent(new Event("input", { bubbles: true }));
            }
        });
    });

    // Range output bubble.
    document.querySelectorAll("[data-range-for]").forEach(function (range) {
        var out = document.querySelector(
            '[data-range-out="' + range.getAttribute("data-range-for") + '"]'
        );
        if (!out) return;
        range.addEventListener("input", function () {
            out.textContent = range.value;
        });
    });

    // Debounced preview autosave (~600 ms after the
    // last edit): POST the form's values to the
    // preview-settings endpoint, then reload the frame
    // so it renders with the session-held values.
    var form = document.querySelector("[data-customize-form]");
    if (!form || !frame) return;
    var themeId = form.getAttribute("data-theme-id");
    var timer = null;
    var csrfInput = form.querySelector('input[name="csrf_token"]');
    function autosave() {
        var body = new URLSearchParams();
        new FormData(form).forEach(function (value, key) {
            if (key !== "csrf_token" && key !== "form_ticket") {
                body.append(key, value);
            }
        });
        // Unchecked checkboxes submit nothing; the
        // endpoint reads absence as false, which is
        // exactly the form's semantics.
        fetch("/admin/themes/" + themeId + "/preview-settings", {
            method: "POST",
            headers: {
                "Content-Type": "application/x-www-form-urlencoded",
                "x-csrf-token": csrfInput ? csrfInput.value : "",
            },
            body: body.toString(),
            credentials: "same-origin",
        }).then(function (r) {
            if (r.ok) {
                var src = frame.getAttribute("src");
                frame.setAttribute("src", src);
            }
        }).catch(function () {
            // A failed autosave costs the live preview
            // only; the draft save path is unaffected.
        });
    }
    form.addEventListener("input", function () {
        window.clearTimeout(timer);
        timer = window.setTimeout(autosave, 600);
    });
    form.addEventListener("change", function () {
        window.clearTimeout(timer);
        timer = window.setTimeout(autosave, 600);
    });
})();

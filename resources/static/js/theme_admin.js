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

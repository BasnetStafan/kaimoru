// Sales admin interactions (vanilla JS, like every script
// in this app), loaded after admin.js on the coupon and
// order pages only. Jobs: the coupon form's conditional
// fields, the order status form's shipping fields, and
// select-all for bulk checkbox groups.

// Coupon form conditional fields: the discount type owns
// which value field exists (fixed shows the amount, percent
// shows the rate, free shipping shows neither and pins the
// scope to the whole order), and the scope owns which
// target pickers exist. Hidden rows disable their controls
// so an irrelevant value can never ride along on submit;
// the server still validates the combination it receives.
(() => {
    document.querySelectorAll("[data-coupon-form]").forEach((form) => {
        const type = form.querySelector("select[name='discount_type']");
        const scope = form.querySelector("select[name='scope']");
        if (!type || !scope) {
            return;
        }
        const setRow = (el, show) => {
            el.hidden = !show;
            el.querySelectorAll("input, select, textarea").forEach((control) => {
                control.disabled = !show;
            });
        };
        const setBadge = (name, required) => {
            const badgeEl = form.querySelector(`[data-scope-badge="${name}"]`);
            if (!badgeEl) {
                return;
            }
            badgeEl.textContent = required ? "必須" : "任意";
            badgeEl.classList.toggle("badge-required", required);
            badgeEl.classList.toggle("badge-optional", !required);
        };
        const sync = () => {
            const typeValue = type.value;
            form.querySelectorAll("[data-coupon-value]").forEach((el) => {
                setRow(el, el.dataset.couponValue === typeValue);
            });
            if (typeValue === "free_shipping" && scope.value !== "order") {
                scope.value = "order";
            }
            scope.disabled = typeValue === "free_shipping";
            const scopeValue = scope.value;
            form.querySelectorAll("[data-coupon-scope]").forEach((el) => {
                setRow(el, el.dataset.couponScope.split(" ").includes(scopeValue));
            });
            setBadge("product", scopeValue === "product");
            setBadge("variant", scopeValue === "variant");
        };
        type.addEventListener("change", sync);
        scope.addEventListener("change", sync);
        sync();
    });
})();

// Order status form shipping fields: shown only while the
// chosen next status is the shipped one.
(() => {
    document.querySelectorAll("[data-order-status-form]").forEach((form) => {
        const status = form.querySelector("select[name='status']");
        if (!status) {
            return;
        }
        const sync = () => {
            const show = status.value === "shipped";
            form.querySelectorAll("[data-shipping-field]").forEach((el) => {
                el.hidden = !show;
                el.querySelectorAll("input, select, textarea").forEach((control) => {
                    control.disabled = !show;
                });
            });
        };
        status.addEventListener("change", sync);
        sync();
    });
})();

// Select-all for bulk checkbox groups (the order list's
// bulk-status selection): the master checkbox toggles every
// box of the named field inside its own form. Pure
// presentation — the POST contract is plain repeated fields
// and works with scripting off.
document.addEventListener("change", (event) => {
    const master = event.target.closest("[data-select-all]");
    if (!master || !master.form) {
        return;
    }
    const name = master.getAttribute("data-select-all");
    master.form
        .querySelectorAll('input[type="checkbox"][name="' + name + '"]')
        .forEach((box) => {
            box.checked = master.checked;
        });
});

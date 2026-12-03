// Product admin interactions (vanilla JS, like every script
// in this app), loaded after admin.js on the product pages
// only. Jobs: the bulk-selection bar and its confirmations,
// the product image gallery's ordering and upload, the
// linked tax-exclusive / tax-inclusive price inputs, the
// variation editor, the tag picker, and the product edit
// form's money snapshot for the change-detecting
// confirmations (taken after the variation editor has
// built its grid, so the combo fields exist).

// Bulk bar confirmations (the submit event cannot tell
// which button was pressed, so these listen for clicks):
// publishing puts the products on the storefront and
// drafting takes them off it, so all three state changes
// confirm first, archive included.
document.addEventListener("click", (event) => {
    const messages = {
        "admin-bulk-publish": "選択した商品を公開しますか？店舗に表示されます",
        "admin-bulk-draft": "選択した商品を下書きにしますか？店舗には表示されなくなります",
        "admin-bulk-archive": "選択した商品をアーカイブしますか？店舗には表示されなくなります",
    };
    const message = event.target ? messages[event.target.id] : undefined;
    if (message && !window.confirm(message)) {
        event.preventDefault();
    }
});

// Product image gallery: the form's ordered image list. The
// first thumbnail is the main image (badged by CSS position);
// the submitted order of the hidden "images" fields is the
// gallery order. Thumbnails reorder by drag or by the move
// buttons, and the remove button detaches an image —
// detaching never deletes the file from disk (uploads live
// under unique generated names; built-in assets are tracked
// files). Uploads post each chosen file straight to the
// upload endpoint, then append the stored image; the file
// input is unnamed on purpose, so it never posts with the
// product form. The CSRF token rides in the x-csrf-token
// header, read from the hidden field the server injects into
// the product form.
(() => {
    const list = document.getElementById("product-image-list");
    if (!list) return;
    const readonly = list.dataset.readonly === "1";
    const fileInput = document.getElementById("product-image-file");
    const dropzone = document.getElementById("product-image-dropzone");
    const status = document.getElementById("product-image-upload-status");
    const errorBox = document.getElementById("product-image-upload-error");
    const preview = document.getElementById("admin-image-preview-img");
    const emptyNote = document.getElementById("product-image-empty");
    const form = document.getElementById("admin-product-form");
    let uploading = false;

    const items = () => Array.from(list.querySelectorAll(".admin-image-item"));

    // Keeps the side states honest after any list change: the
    // preview shows the main (first) image, and the empty note
    // shows only with no images.
    const sync = () => {
        const current = items();
        if (preview) {
            const first = current[0];
            if (first) {
                preview.src = first.querySelector("img").src;
                preview.hidden = false;
            } else {
                preview.hidden = true;
            }
        }
        if (emptyNote) {
            emptyNote.hidden = current.length > 0;
        }
    };

    const showError = (message) => {
        if (!errorBox) return;
        errorBox.textContent = message;
        errorBox.hidden = false;
    };

    // Builds one gallery item in exactly the server-rendered
    // shape, so delegated handlers treat it the same.
    const buildItem = (path) => {
        const item = document.createElement("div");
        item.className = "admin-image-item";
        if (!readonly) item.draggable = true;
        const img = document.createElement("img");
        img.src = path;
        img.alt = "";
        img.draggable = false;
        const input = document.createElement("input");
        input.type = "hidden";
        input.name = "images";
        input.value = path;
        const alt = document.createElement("input");
        alt.type = "text";
        alt.name = "image_alt";
        alt.value = "";
        alt.placeholder = "代替テキスト（任意）";
        alt.className = "admin-image-alt";
        alt.setAttribute("aria-label", "画像の代替テキスト");
        if (readonly) alt.disabled = true;
        const badge = document.createElement("span");
        badge.className = "admin-image-main-badge";
        badge.textContent = "メイン";
        item.append(img, input, alt, badge);
        if (!readonly) {
            const actions = document.createElement("div");
            actions.className = "admin-image-item-actions";
            const left = document.createElement("button");
            left.type = "button";
            left.className = "text-button";
            left.dataset.moveImage = "-1";
            left.setAttribute("aria-label", "左へ移動");
            left.textContent = "◀";
            const right = document.createElement("button");
            right.type = "button";
            right.className = "text-button";
            right.dataset.moveImage = "1";
            right.setAttribute("aria-label", "右へ移動");
            right.textContent = "▶";
            const remove = document.createElement("button");
            remove.type = "button";
            remove.className = "text-button";
            remove.dataset.removeImage = "";
            remove.setAttribute("aria-label", "画像を外す");
            remove.textContent = "×";
            actions.append(left, right, remove);
            item.append(actions);
        }
        return item;
    };

    if (!readonly) {
        // Delegated at the list: items the upload adds later
        // wire the same way.
        list.addEventListener("click", (event) => {
            const remove = event.target.closest("[data-remove-image]");
            if (remove) {
                remove.closest(".admin-image-item").remove();
                sync();
                document.dispatchEvent(new CustomEvent("product-images-changed"));
                return;
            }
            const move = event.target.closest("[data-move-image]");
            if (move) {
                const item = move.closest(".admin-image-item");
                const dir = parseInt(move.dataset.moveImage, 10);
                const sibling =
                    dir < 0 ? item.previousElementSibling : item.nextElementSibling;
                if (sibling && sibling.classList.contains("admin-image-item")) {
                    if (dir < 0) {
                        list.insertBefore(item, sibling);
                    } else {
                        list.insertBefore(sibling, item);
                    }
                    sync();
                }
            }
        });

        // Drag reorder: dropping on a thumbnail's left or
        // right half places the dragged item before or after it.
        let dragged = null;
        list.addEventListener("dragstart", (event) => {
            const item = event.target.closest(".admin-image-item");
            if (item) {
                dragged = item;
                item.classList.add("is-dragging");
                event.dataTransfer.effectAllowed = "move";
            }
        });
        list.addEventListener("dragover", (event) => {
            if (!dragged) return;
            event.preventDefault();
            event.dataTransfer.dropEffect = "move";
        });
        list.addEventListener("drop", (event) => {
            if (!dragged) return;
            event.preventDefault();
            const target = event.target.closest(".admin-image-item");
            if (target && target !== dragged) {
                const rect = target.getBoundingClientRect();
                if (event.clientX < rect.left + rect.width / 2) {
                    list.insertBefore(dragged, target);
                } else {
                    list.insertBefore(dragged, target.nextElementSibling);
                }
            }
            dragged.classList.remove("is-dragging");
            dragged = null;
            sync();
        });
        list.addEventListener("dragend", () => {
            if (dragged) {
                dragged.classList.remove("is-dragging");
                dragged = null;
            }
        });
    }

    const uploadOne = async (file) => {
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
                (data && (data.message || data.error)) || "アップロードに失敗しました。"
            );
        }
        return data.url;
    };

    const uploadFiles = async (files) => {
        if (!files || files.length === 0 || uploading) return;
        uploading = true;
        if (errorBox) errorBox.hidden = true;
        if (status) {
            status.textContent = "アップロード中…";
            status.hidden = false;
        }
        try {
            for (const file of Array.from(files)) {
                const url = await uploadOne(file);
                list.append(buildItem(url));
                // Announced only after the append: the
                // variant grid rebuilds its image choices
                // from the gallery when this fires, so an
                // event sent any earlier reaches it one
                // image behind.
                document.dispatchEvent(new CustomEvent("product-images-changed"));
                sync();
            }
            if (status) status.textContent = "アップロードしました";
        } catch (error) {
            showError(error.message || "アップロードに失敗しました。");
            if (status) status.hidden = true;
        } finally {
            uploading = false;
            if (fileInput) {
                // Reset so picking the same files again re-fires change.
                fileInput.value = "";
            }
        }
    };

    if (fileInput) {
        fileInput.addEventListener("change", () => {
            if (fileInput.files && fileInput.files.length > 0) {
                uploadFiles(fileInput.files);
            }
        });
    }

    if (dropzone) {
        ["dragenter", "dragover"].forEach((type) => {
            dropzone.addEventListener(type, (event) => {
                event.preventDefault();
                dropzone.classList.add("is-dragover");
            });
        });
        ["dragleave", "drop"].forEach((type) => {
            dropzone.addEventListener(type, (event) => {
                event.preventDefault();
                dropzone.classList.remove("is-dragover");
            });
        });
        dropzone.addEventListener("drop", (event) => {
            const files = event.dataTransfer && event.dataTransfer.files;
            if (files && files.length > 0) {
                uploadFiles(files);
            }
        });
    }

    sync();
})();

// Bulk-selection bar: visible only while at least one row is
// checked, with the live count; the header checkbox toggles
// the page's rows.
(() => {
    const bar = document.getElementById("admin-bulk-bar");
    if (!bar) return;
    const count = document.getElementById("admin-bulk-count");
    const boxes = () => Array.from(document.querySelectorAll(".admin-row-check"));
    const sync = () => {
        const n = boxes().filter((b) => b.checked).length;
        bar.hidden = n === 0;
        if (count) count.textContent = n + "件選択中";
    };
    boxes().forEach((b) => b.addEventListener("change", sync));
    const all = document.getElementById("admin-check-all");
    if (all) {
        all.addEventListener("change", () => {
            boxes().forEach((b) => { b.checked = all.checked; });
            sync();
        });
    }
    sync();
})();

// Linked 税抜 / 税込 price inputs (product form): typing in
// either field updates the other at the selected tax class's
// rate, using the server's own div-round rule (pricing.rs),
// so the preview never disagrees with what a save stores.
// The sale price's 税抜 companion and the variant grid's
// 税抜 cells carry no name, so they never submit; the base
// price pair is the exception — in 税抜 mode its named
// 税抜 field submits, and the server converts it on save.
let museTaxRounding = "floor";
function museDivRound(n, d) {
    if (d <= 0 || n <= 0) return 0;
    if (museTaxRounding === "ceil") return Math.floor((n + d - 1) / d);
    if (museTaxRounding === "round")
        return Math.floor((n + Math.floor(d / 2)) / d);
    return Math.floor(n / d);
}
function museTaxRate() {
    const sel = document.querySelector('select[name="tax_class_id"]');
    if (!sel) return 0;
    const opt = sel.options[sel.selectedIndex];
    const rate = opt ? parseInt(opt.getAttribute("data-rate") || "0", 10) : 0;
    return Number.isNaN(rate) ? 0 : rate;
}
function museExclFromIncl(value) {
    if (value === null || value === undefined || value === "") return "";
    const incl = parseInt(value, 10);
    if (Number.isNaN(incl)) return "";
    const rate = museTaxRate();
    return String(rate > 0 ? museDivRound(incl * 100, 100 + rate) : incl);
}
function museInclFromExcl(value) {
    if (value === null || value === undefined || value === "") return "";
    const excl = parseInt(value, 10);
    if (Number.isNaN(excl)) return "";
    const rate = museTaxRate();
    return String(rate > 0 ? museDivRound(excl * (100 + rate), 100) : excl);
}

(() => {
    const classSel = document.querySelector('select[name="tax_class_id"]');
    if (!classSel) return;
    museTaxRounding = classSel.getAttribute("data-rounding") || "floor";
    const priceIncl = document.querySelector('input[name="price_yen"]');
    const priceExcl = document.querySelector('input[name="price_excl_yen"]');
    const modeSel = document.querySelector('select[name="price_mode"]');
    const saleIncl = document.getElementById("sale_price_yen");
    const saleExcl = document.getElementById("sale_price_excl_yen");
    const exclMode = () => modeSel && modeSel.value === "excl";
    // First render: fill the 税抜 companions from the stored
    // 税込 values (the edit form leaves them blank).
    if (priceIncl && priceExcl && !exclMode() && priceExcl.value === "") {
        priceExcl.value = museExclFromIncl(priceIncl.value);
    }
    if (saleIncl && saleExcl) {
        saleExcl.value = museExclFromIncl(saleIncl.value);
        saleIncl.addEventListener("input", () => {
            saleExcl.value = museExclFromIncl(saleIncl.value);
        });
        saleExcl.addEventListener("input", () => {
            saleIncl.value = museInclFromExcl(saleExcl.value);
        });
    }
    if (priceIncl && priceExcl) {
        // The base pair follows the input-mode select: in 税抜
        // mode the 税抜 field drives (the server converts it on
        // save); in 税込 mode the 税抜 field is the derived
        // preview, and typing there stays inert, as before.
        priceExcl.addEventListener("input", () => {
            if (exclMode()) priceIncl.value = museInclFromExcl(priceExcl.value);
        });
        priceIncl.addEventListener("input", () => {
            if (!exclMode()) priceExcl.value = museExclFromIncl(priceIncl.value);
        });
        if (modeSel) {
            modeSel.addEventListener("change", () => {
                if (exclMode()) {
                    priceIncl.value = museInclFromExcl(priceExcl.value);
                } else {
                    priceExcl.value = museExclFromIncl(priceIncl.value);
                }
            });
        }
    }
    classSel.addEventListener("change", () => {
        if (priceIncl && priceExcl) {
            if (exclMode()) {
                priceIncl.value = museInclFromExcl(priceExcl.value);
            } else {
                priceExcl.value = museExclFromIncl(priceIncl.value);
            }
        }
        if (saleIncl && saleExcl) {
            saleExcl.value = museExclFromIncl(saleIncl.value);
        }
        document.dispatchEvent(new CustomEvent("muse:tax-rate-changed"));
    });
    // Variant grid cells: a 税抜 cell edit rewrites its 税込
    // cell (whose own input event then updates the grid
    // memory through the editor's listener); a 税込 edit
    // refreshes its 税抜 cell.
    document.addEventListener("input", (event) => {
        const target = event.target;
        if (!target.dataset || !target.dataset.comboKey) return;
        const field = target.dataset.comboField;
        if (field !== "price" && field !== "price_excl") return;
        const grid = document.getElementById("variant-grid");
        if (!grid || !grid.contains(target)) return;
        let inclInput = null;
        let exclInput = null;
        grid.querySelectorAll("input").forEach((input) => {
            if (input.dataset.comboKey !== target.dataset.comboKey) return;
            if (input.dataset.comboField === "price") inclInput = input;
            if (input.dataset.comboField === "price_excl") exclInput = input;
        });
        if (field === "price_excl" && inclInput) {
            inclInput.value = museInclFromExcl(target.value);
            inclInput.dispatchEvent(new Event("input", { bubbles: true }));
        } else if (field === "price" && exclInput) {
            exclInput.value = museExclFromIncl(target.value);
        }
    });
})();

// Variation editor (product form): repeatable axis blocks with
// their options, the template presets, and the combination
// stock grid. The grid is the cartesian product of the current
// axes/options in form order (first axis slowest) — the same
// order the server regenerates — and each row posts its stock
// as combo_stock[<i>]. The server validates and rebuilds the
// matrix authoritatively; this grid is an editing convenience.
(() => {
    const root = document.getElementById("variant-editor");
    if (!root) return;
    const axesBox = document.getElementById("variant-axes");
    const grid = document.getElementById("variant-grid");
    const readonly = root.dataset.readonly === "1";
    const MAX_AXES = 5;
    const MAX_OPTIONS = 5;
    // Static presets: one click inserts the header and
    // its usual options, all editable before saving.
    const PRESETS = {
        size: { name: "サイズ", options: ["S", "M", "L", "XL"] },
        color: { name: "カラー", options: ["ブラック", "ホワイト", "グレー", "ネイビー", "レッド"] },
        shoe: { name: "靴サイズ", options: ["23.0", "24.0", "25.0", "26.0", "27.0"] },
        volume: { name: "容量", options: ["300ml", "500ml", "1L"] },
    };
    const parseJson = (id) => {
        const el = document.getElementById(id);
        try {
            return JSON.parse(el ? el.textContent : "[]") || [];
        } catch (e) {
            return [];
        }
    };
    // Stored combinations by option-value tuple: the prefill
    // source that survives renames and reorders in the editor.
    // Each entry is the combination's full field set.
    const existingByKey = new Map();
    parseJson("variant-existing-combos").forEach((combo) => {
        existingByKey.set(combo.values.join("\u0001"), combo);
    });
    const postedCombos = parseJson("variant-grid-combos");
    // Field sets typed into this grid, kept by combination key
    // so a re-render (an option renamed elsewhere) loses
    // nothing.
    const gridMemory = new Map();

    const blankCombo = () => ({
        stock: "0",
        price: "",
        sku: "",
        jan: "",
        image: "",
        enabled: true,
        incoming: "",
        incomingDate: "",
    });
    const comboOf = (raw) => {
        const base = blankCombo();
        if (!raw) return base;
        return {
            stock: raw.stock == null ? "0" : String(raw.stock),
            price: raw.price == null ? "" : String(raw.price),
            sku: raw.sku || "",
            jan: raw.jan || "",
            image: raw.image || "",
            enabled: raw.enabled !== false,
            incoming:
                raw.incoming == null || raw.incoming === 0
                    ? ""
                    : String(raw.incoming),
            incomingDate: raw.incomingDate || "",
        };
    };
    // The image choices a combination may point at: the form's
    // current gallery, read live so uploads join the list.
    const imagePaths = () =>
        Array.from(
            document.querySelectorAll(
                '#product-image-list input[name="images"]'
            )
        ).map((input) => input.value);

    const axisBlocks = () => Array.from(axesBox.querySelectorAll("[data-axis-block]"));
    const optionSpans = (block) => Array.from(block.querySelectorAll(".variant-option"));

    // Rewrites every field name from the blocks' positions, so
    // removals never leave index gaps for the server to collapse.
    function reindex() {
        axisBlocks().forEach((block, i) => {
            block.querySelector(".variant-axis-head input[type=hidden]").name =
                "axes[" + i + "][id]";
            block.querySelector(".variant-axis-head input[type=text]").name =
                "axes[" + i + "][name]";
            optionSpans(block).forEach((span, j) => {
                span.querySelector('input[type=hidden]').name =
                    "axes[" + i + "][options][" + j + "][id]";
                span.querySelector('input[type=text]').name =
                    "axes[" + i + "][options][" + j + "][value]";
            });
        });
    }

    function collectAxes() {
        return axisBlocks().map((block) => ({
            name: block.querySelector(".variant-axis-head input[type=text]").value,
            options: optionSpans(block).map(
                (span) => span.querySelector('input[type=text]').value
            ),
        }));
    }

    function cartesian(lists) {
        let combos = [[]];
        for (const list of lists) {
            const next = [];
            for (const combo of combos) {
                for (const item of list) {
                    next.push(combo.concat([item]));
                }
            }
            combos = next;
        }
        return combos;
    }

    // Builds one combination field as a labelled block: the
    // caption sits over its control, so every input states
    // what it is and — through the card it sits in — which
    // combination it belongs to.
    const FIELD_CAPTIONS = {
        stock: "在庫",
        price: "価格（任意）",
        price_excl: "税抜価格（換算）",
        sku: "SKU",
        jan: "JAN",
        image: "画像",
        enabled: "販売",
        incoming: "入荷予定数",
        incomingDate: "入荷予定日",
    };
    function gridField(k, key, field, value, attrs) {
        const wrap = document.createElement("label");
        wrap.className = "variant-field";
        const caption = document.createElement("span");
        caption.className = "variant-field-name";
        caption.textContent = FIELD_CAPTIONS[field] || field;
        wrap.append(caption);
        const input = document.createElement(attrs.select ? "select" : "input");
        if (!attrs.select) {
            input.type = attrs.type || "text";
            if (attrs.numeric) input.inputMode = "numeric";
            if (attrs.placeholder) input.placeholder = attrs.placeholder;
        }
        if (attrs.name) input.name = attrs.name + "[" + k + "]";
        input.dataset.comboKey = key;
        input.dataset.comboField = field;
        if (attrs.select) {
            const none = document.createElement("option");
            none.value = "";
            none.textContent = "なし";
            input.append(none);
            imagePaths().forEach((path) => {
                const option = document.createElement("option");
                option.value = path;
                option.textContent = path.split("/").pop();
                input.append(option);
            });
        }
        if (attrs.checkbox) {
            input.type = "checkbox";
            input.value = "1";
            input.checked = !!value;
        } else {
            input.value = value;
        }
        if (readonly) input.disabled = true;
        if (attrs.checkbox) {
            // An unchecked checkbox posts nothing, which the
            // server cannot tell from a form that predates the
            // toggle. A hidden 0 under the same name makes the
            // state explicit either way (the 1 follows when on).
            const off = document.createElement("input");
            off.type = "hidden";
            off.name = input.name;
            off.value = "0";
            if (readonly) off.disabled = true;
            wrap.append(off, input);
            return wrap;
        }
        wrap.append(input);
        return wrap;
    }

    // Renders the combinations as colour blocks: one tinted
    // block per first-axis value (サイズ S, then M), holding
    // one card per combination whose header names the
    // remaining axes (カラー: ブラック), so every input sits
    // inside the block and the card of the variation it
    // belongs to. Block tints cycle a small palette.
    function renderGrid() {
        const axes = collectAxes();
        const combos = cartesian(axes.map((a) => a.options));
        grid.innerHTML = "";
        const groups = new Map();
        combos.forEach((values, k) => {
            const key = values.join("\u0001");
            const data = gridMemory.has(key)
                ? gridMemory.get(key)
                : existingByKey.has(key)
                  ? comboOf(existingByKey.get(key))
                  : postedCombos.length === combos.length
                    ? comboOf(postedCombos[k])
                    : blankCombo();
            gridMemory.set(key, data);
            const groupValue = values.length ? values[0] : "";
            if (!groups.has(groupValue)) {
                groups.set(groupValue, []);
            }
            groups.get(groupValue).push({ values, k, key, data });
        });
        let groupIndex = 0;
        groups.forEach((items, groupValue) => {
            const group = document.createElement("section");
            group.className = "variant-group variant-group-" + (groupIndex % 5);
            groupIndex += 1;
            if (axes.length && groupValue !== "") {
                const head = document.createElement("h4");
                head.className = "variant-group-head";
                const axisName = document.createElement("span");
                axisName.className = "variant-group-axis";
                axisName.textContent = axes[0].name || "バリエーション";
                const value = document.createElement("span");
                value.className = "variant-group-value";
                value.textContent = groupValue;
                const count = document.createElement("span");
                count.className = "variant-group-count";
                count.textContent = items.length + "通り";
                head.append(axisName, value, count);
                group.append(head);
            }
            items.forEach(({ values, k, key, data }) => {
                const card = document.createElement("div");
                card.className = "variant-card";
                const rest = values.slice(1);
                if (rest.length) {
                    const cardHead = document.createElement("div");
                    cardHead.className = "variant-card-head";
                    cardHead.textContent = rest
                        .map((v, i) => {
                            const name = axes[i + 1] && axes[i + 1].name;
                            return name ? name + "：" + v : v;
                        })
                        .join(" ・ ");
                    card.append(cardHead);
                } else if (!values.length) {
                    const cardHead = document.createElement("div");
                    cardHead.className = "variant-card-head";
                    cardHead.textContent = "バリエーションなし";
                    card.append(cardHead);
                }
                const fields = document.createElement("div");
                fields.className = "variant-card-fields";
                fields.append(
                    gridField(k, key, "stock", data.stock, {
                        name: "combo_stock",
                        numeric: true,
                    })
                );
                fields.append(
                    gridField(k, key, "price", data.price, {
                        name: "combo_price",
                        numeric: true,
                    })
                );
                fields.append(
                    gridField(
                        k,
                        key,
                        "price_excl",
                        museExclFromIncl(
                            data.price === null || data.price === undefined
                                ? ""
                                : String(data.price)
                        ),
                        {
                            name: "",
                            numeric: true,
                        }
                    )
                );
                fields.append(
                    gridField(k, key, "sku", data.sku, {
                        name: "combo_sku",
                    })
                );
                fields.append(
                    gridField(k, key, "jan", data.jan, {
                        name: "combo_jan",
                        numeric: true,
                    })
                );
                fields.append(
                    gridField(k, key, "image", data.image, {
                        name: "combo_image",
                        select: true,
                    })
                );
                fields.append(
                    gridField(k, key, "enabled", data.enabled, {
                        name: "combo_enabled",
                        checkbox: true,
                    })
                );
                fields.append(
                    gridField(k, key, "incoming", data.incoming, {
                        name: "combo_incoming",
                        numeric: true,
                    })
                );
                fields.append(
                    gridField(k, key, "incomingDate", data.incomingDate, {
                        name: "combo_incoming_date",
                        type: "date",
                    })
                );
                card.append(fields);
                group.append(card);
            });
            grid.append(group);
        });
    }

    function makeOption(value) {
        const span = document.createElement("span");
        span.className = "variant-option";
        const id = document.createElement("input");
        id.type = "hidden";
        id.value = "";
        const text = document.createElement("input");
        text.type = "text";
        text.placeholder = "選択肢";
        text.value = value || "";
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "text-button";
        remove.dataset.removeOption = "";
        remove.textContent = "×";
        span.append(id, text, remove);
        return span;
    }

    function addAxis(name, optionValues) {
        if (axisBlocks().length >= MAX_AXES) return;
        const block = document.createElement("div");
        block.className = "variant-axis";
        block.dataset.axisBlock = "";
        const head = document.createElement("div");
        head.className = "variant-axis-head";
        const id = document.createElement("input");
        id.type = "hidden";
        id.value = "";
        const label = document.createElement("label");
        label.textContent = "見出し ";
        const nameInput = document.createElement("input");
        nameInput.type = "text";
        nameInput.placeholder = "例：サイズ";
        nameInput.value = name || "";
        label.append(nameInput);
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "text-button";
        remove.dataset.removeAxis = "";
        remove.textContent = "この見出しを削除";
        head.append(id, label, remove);
        const options = document.createElement("div");
        options.className = "variant-options";
        (optionValues && optionValues.length ? optionValues : [""]).forEach((value) => {
            options.append(makeOption(value));
        });
        const add = document.createElement("button");
        add.type = "button";
        add.className = "secondary-button";
        add.dataset.addOption = "";
        add.textContent = "選択肢を追加";
        block.append(head, options, add);
        axesBox.append(block);
        reindex();
        renderGrid();
    }

    root.addEventListener("click", (event) => {
        const target = event.target;
        if (!(target instanceof HTMLElement)) return;
        if (target.id === "variant-add-axis") {
            addAxis("", [""]);
        } else if (target.hasAttribute("data-remove-axis")) {
            target.closest("[data-axis-block]").remove();
            reindex();
            renderGrid();
        } else if (target.hasAttribute("data-add-option")) {
            const block = target.closest("[data-axis-block]");
            if (optionSpans(block).length >= MAX_OPTIONS) return;
            block.querySelector(".variant-options").append(makeOption(""));
            reindex();
            renderGrid();
        } else if (target.hasAttribute("data-remove-option")) {
            const block = target.closest("[data-axis-block]");
            if (optionSpans(block).length <= 1) return;
            target.closest(".variant-option").remove();
            reindex();
            renderGrid();
        }
    });

    const preset = document.getElementById("variant-preset");
    if (preset) {
        preset.addEventListener("change", () => {
            const chosen = PRESETS[preset.value];
            if (chosen) {
                addAxis(chosen.name, chosen.options.slice());
            }
            preset.value = "";
        });
    }

    root.addEventListener("input", (event) => {
        if (event.target.closest("#variant-grid")) {
            const target = event.target;
            const entry = gridMemory.get(target.dataset.comboKey) || blankCombo();
            entry[target.dataset.comboField] =
                target.type === "checkbox" ? target.checked : target.value;
            gridMemory.set(target.dataset.comboKey, entry);
        } else if (event.target.closest("#variant-axes")) {
            renderGrid();
        }
    });
    root.addEventListener("change", (event) => {
        if (event.target.closest("#variant-grid")) {
            const target = event.target;
            const entry = gridMemory.get(target.dataset.comboKey) || blankCombo();
            entry[target.dataset.comboField] =
                target.type === "checkbox" ? target.checked : target.value;
            gridMemory.set(target.dataset.comboKey, entry);
        }
    });
    document.addEventListener("product-images-changed", () => {
        renderGrid();
    });
    document.addEventListener("muse:tax-rate-changed", () => {
        renderGrid();
    });

    reindex();
    renderGrid();
})();

// Tag picker on the product form: the panel's checkboxes are
// the submitted data (the tag_ids fields, unchanged); the chip
// row above them is a mirror. Adding goes through the panel —
// chips are only ever created from the master tag list, never
// from typed text.
(() => {
    const panel = document.getElementById("tag-panel");
    const chipsRow = document.getElementById("tag-chips");
    const addButton = document.getElementById("tag-add-button");
    if (!panel || !chipsRow || !addButton) {
        return;
    }
    const boxFor = (id) => panel.querySelector(`input[name="tag_ids"][value="${id}"]`);
    const labelOf = (box) => box.closest("label").textContent.trim();
    const makeChip = (box) => {
        const chip = document.createElement("span");
        chip.className = "admin-badge tag-chip-selected";
        chip.append(document.createTextNode(labelOf(box)));
        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "tag-chip-remove";
        remove.dataset.removeTag = box.value;
        remove.setAttribute("aria-label", `${labelOf(box)}を外す`);
        remove.textContent = "×";
        if (box.disabled) {
            remove.disabled = true;
        }
        chip.append(remove);
        return chip;
    };
    addButton.addEventListener("click", () => {
        panel.hidden = !panel.hidden;
    });
    const tagSearch = panel.querySelector("[data-tag-search]");
    const tagEmpty = panel.querySelector("[data-tag-empty]");
    if (tagSearch) {
        const applyTagFilter = () => {
            const q = tagSearch.value.trim().toLowerCase();
            let anyVisible = false;
            panel.querySelectorAll("label").forEach((row) => {
                const show = !q || row.textContent.trim().toLowerCase().includes(q);
                row.hidden = !show;
                if (show) {
                    anyVisible = true;
                }
            });
            if (tagEmpty) {
                tagEmpty.hidden = anyVisible;
            }
        };
        tagSearch.addEventListener("input", applyTagFilter);
        tagSearch.addEventListener("search", applyTagFilter);
    }
    panel.addEventListener("change", (event) => {
        const box = event.target;
        if (box.name !== "tag_ids") {
            return;
        }
        const existing = chipsRow.querySelector(`[data-remove-tag="${box.value}"]`);
        if (box.checked && !existing) {
            chipsRow.append(makeChip(box));
        } else if (!box.checked && existing) {
            existing.closest(".tag-chip-selected").remove();
        }
    });
    chipsRow.addEventListener("click", (event) => {
        const remove = event.target.closest("[data-remove-tag]");
        if (!remove) {
            return;
        }
        const box = boxFor(remove.dataset.removeTag);
        if (box) {
            box.checked = false;
        }
        remove.closest(".tag-chip-selected").remove();
    });
})();

document.querySelectorAll("#admin-product-form").forEach((form) => {
    if (form.querySelector("[name=expected]")) {
        moneySnapshots.set(form, moneySignature(form));
    }
});

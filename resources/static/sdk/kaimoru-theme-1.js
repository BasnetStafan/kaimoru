/*
 * Kaimoru Theme SDK — major version 1.
 *
 * The platform layer between DB-stored themes and the
 * shop's JSON API (internal themes design record Addendum A). Themes
 * consume this file; they never contain or fork it
 * (SDK-1). Within major 1 the surface is additive-only:
 * functions and elements may be added, never removed,
 * renamed or re-meant (SDK-2). A breaking change ships
 * as kaimoru-theme-2.js alongside this file.
 *
 * Rendering discipline (SDK-4): every helper in this
 * file builds DOM with createElement / textContent /
 * setAttribute. No data value is ever inserted as HTML,
 * so an author using the SDK cannot forget escaping —
 * the unsafe construction is absent, not discouraged.
 * The SDK smoke tests grep this file for the forbidden
 * assignment to keep it that way.
 *
 * The SDK never computes a price, a tax or a total:
 * prices arrive computed in the API DTOs and totals
 * arrive in the cart read. Formatters only format
 * (SDK-3), and each one mirrors the compiled
 * storefront's rendered output, proven against golden
 * fixtures.
 */
(function () {
  "use strict";

  var API_BASE = "/api/v1";
  var BEACON_URL = "/api/v1/theme-errors";
  var BEACON_MAX_PER_PAGE = 3;
  var BEACON_MESSAGE_CAP = 500;
  var BEACON_STACK_CAP = 2000;

  var settings = window.KAIMORU_THEME_SETTINGS || {};

  // -----------------------------------------------------
  // Embedded page data (§A.5): a first-paint optimisation,
  // never a source of truth (SDK-6). Absent or invalid is
  // a normal state — the SDK fetches instead.
  // -----------------------------------------------------
  var pageData = null;
  (function readPageData() {
    var block = document.querySelector("script[data-kaimoru-page-data]");
    if (!block) return;
    try {
      var parsed = JSON.parse(block.textContent || "");
      if (parsed && typeof parsed === "object") pageData = parsed;
    } catch (e) {
      pageData = null;
    }
  })();

  function pageSlot() {
    return pageData && pageData.slot ? String(pageData.slot) : "";
  }

  function pageThemeId() {
    return pageData && typeof pageData.theme_id === "number"
      ? pageData.theme_id
      : null;
  }

  function embedded(key) {
    if (!pageData || !pageData.data) return undefined;
    return pageData.data[key];
  }

  // -----------------------------------------------------
  // Error beacon (§A.6): capped, de-duplicated, code-only
  // telemetry. At most 3 reports per page load; nothing
  // about the visitor is ever included.
  // -----------------------------------------------------
  var beaconCount = 0;
  var beaconSeen = {};

  function reportError(message, stack) {
    try {
      if (beaconCount >= BEACON_MAX_PER_PAGE) return;
      var msg = String(message == null ? "" : message).slice(0, BEACON_MESSAGE_CAP);
      if (!msg || beaconSeen[msg]) return;
      beaconSeen[msg] = true;
      beaconCount += 1;
      var payload = {
        theme_id: pageThemeId(),
        slot: pageSlot(),
        path: window.location.pathname,
        message: msg,
        stack: stack ? String(stack).slice(0, BEACON_STACK_CAP) : null,
      };
      var body = JSON.stringify(payload);
      if (navigator.sendBeacon) {
        navigator.sendBeacon(
          BEACON_URL,
          new Blob([body], { type: "application/json" })
        );
      } else {
        fetch(BEACON_URL, {
          method: "POST",
          body: body,
          headers: { "Content-Type": "application/json" },
          keepalive: true,
          credentials: "same-origin",
        }).catch(function () {});
      }
    } catch (e) {
      /* The beacon must never throw into the page. */
    }
  }

  window.addEventListener("error", function (event) {
    reportError(event.message || "unknown error", event.error && event.error.stack);
  });
  window.addEventListener("unhandledrejection", function (event) {
    var reason = event.reason;
    reportError(
      (reason && reason.message) || String(reason || "unhandled rejection"),
      reason && reason.stack
    );
  });

  // -----------------------------------------------------
  // Data client (§A.3a): typed results, in-flight
  // de-duplication of identical GETs, one backed-off
  // retry on 429 for reads and never for writes.
  // -----------------------------------------------------
  var inflight = {};

  function request(method, path, body, isRetry) {
    var url = API_BASE + path;
    if (method === "GET" && !isRetry && inflight[url]) return inflight[url];
    var promise = fetch(url, {
      method: method,
      credentials: "same-origin",
      headers: body ? { "Content-Type": "application/json" } : undefined,
      body: body ? JSON.stringify(body) : undefined,
    })
      .then(function (res) {
        return res
          .json()
          .catch(function () {
            return null;
          })
          .then(function (data) {
            if (res.status === 429 && method === "GET" && !isRetry) {
              return new Promise(function (resolve) {
                setTimeout(resolve, 800);
              }).then(function () {
                return request(method, path, body, true);
              });
            }
            if (res.ok) return { ok: true, status: res.status, data: data };
            return {
              ok: false,
              status: res.status,
              error: (data && data.error) || "internal_error",
              data: data,
            };
          });
      })
      .catch(function () {
        return { ok: false, status: 0, error: "network_error", data: null };
      });
    if (method === "GET" && !isRetry) {
      inflight[url] = promise;
      promise.then(function () {
        delete inflight[url];
      });
    }
    return promise;
  }

  function get(path) {
    return request("GET", path, null, false);
  }

  function post(path, body) {
    return request("POST", path, body || {}, false);
  }

  var api = {
    listProducts: function (page) {
      return get("/products?page=" + encodeURIComponent(page || 1));
    },
    getProduct: function (id) {
      return get("/products/" + encodeURIComponent(id));
    },
    searchProducts: function (params) {
      params = params || {};
      var parts = [];
      function add(name, value) {
        if (value !== undefined && value !== null && value !== "") {
          parts.push(name + "=" + encodeURIComponent(value));
        }
      }
      add("q", params.q);
      add("category", params.category);
      add("min_price_yen", params.min_price_yen);
      add("max_price_yen", params.max_price_yen);
      add("sort", params.sort);
      if (params.in_stock) add("in_stock", "1");
      add("page", params.page || 1);
      return get("/products/search?" + parts.join("&"));
    },
    ranking: function (count) {
      return get("/products/ranking?count=" + encodeURIComponent(count || 8));
    },
    categories: function () {
      return get("/categories");
    },
    store: function () {
      return get("/store");
    },
    theme: function () {
      return get("/theme");
    },
    wishlist: function () {
      return get("/wishlist");
    },
    wishlistToggle: function (productId) {
      return post("/wishlist/toggle", { product_id: productId });
    },
  };

  // -----------------------------------------------------
  // Cart (§A.3a): every mutation funnels through here so
  // the cart-changed event is reliable — independently
  // placed components stay in sync without the author
  // wiring them together.
  // -----------------------------------------------------
  function announceCart(cartData) {
    window.dispatchEvent(
      new CustomEvent("kaimoru:cart-changed", { detail: cartData })
    );
  }

  var cart = {
    view: function () {
      return get("/cart");
    },
    ensure: function () {
      return post("/cart", {}).then(function (r) {
        if (r.ok) announceCart(r.data);
        return r;
      });
    },
    add: function (productId, variantId, quantity) {
      var body = { product_id: productId, quantity: quantity || 1 };
      if (variantId !== undefined && variantId !== null) {
        body.variant_id = variantId;
      }
      return post("/cart/items", body).then(function (r) {
        if (r.ok) announceCart(r.data);
        return r;
      });
    },
    update: function (variantId, quantity) {
      return post("/cart/items/update", {
        variant_id: variantId,
        quantity: quantity,
      }).then(function (r) {
        if (r.ok) announceCart(r.data);
        return r;
      });
    },
    remove: function (variantId) {
      return post("/cart/items/remove", { variant_id: variantId }).then(
        function (r) {
          if (r.ok) announceCart(r.data);
          return r;
        }
      );
    },
  };

  // -----------------------------------------------------
  // Formatters (§A.3b): each mirrors the compiled
  // storefront's rendered strings. Prices arrive
  // computed; these functions only format them.
  // -----------------------------------------------------
  function groupThousands(value) {
    var sign = value < 0 ? "-" : "";
    var digits = String(Math.abs(value));
    return sign + digits.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  }

  var fmt = {
    /* The catalogue price format: ￥2,980. */
    price: function (yen) {
      return "￥" + groupThousands(yen);
    },
    /* The card's badge, in the compiled card's own
       priority order; null when no badge applies. */
    badge: function (p) {
      if (p.track_stock && !p.allow_backorder && p.stock === 0) {
        return { text: "売り切れ", kind: "state" };
      }
      if (p.is_preorder) return { text: "予約受付中", kind: "state" };
      if (p.allow_backorder && p.stock === 0) {
        return { text: "入荷次第発送", kind: "state" };
      }
      if (p.track_stock && p.stock <= p.low_stock_threshold) {
        return { text: "残りわずか", kind: "state" };
      }
      if (p.sale_percent_off > 0) {
        return { text: p.sale_percent_off + "%OFF", kind: "promo" };
      }
      if (p.discount_percent > 0) {
        return { text: p.discount_percent + "%OFF", kind: "promo" };
      }
      if (p.is_new) return { text: "NEW", kind: "promo" };
      return null;
    },
    /* Whether a sale is in force for display: the
       regular price stands above the effective price. */
    saleActive: function (p) {
      return p.regular_price_yen > p.price_yen;
    },
    /* ★4.0（12件） — only when reviews exist. */
    ratingText: function (p) {
      if (!p.rating || !p.rating.count) return null;
      var avg =
        p.rating.average == null ? "" : Number(p.rating.average).toFixed(1);
      return "★" + avg + "（" + p.rating.count + "件）";
    },
    /* The product page's points note figure. */
    pointsEarn: function (p) {
      return p.points_earn_per_unit == null ? null : p.points_earn_per_unit;
    },
  };

  // -----------------------------------------------------
  // Safe render helpers (§A.3c): DOM construction only.
  // -----------------------------------------------------
  function h(tag, className, text) {
    var node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined && text !== null) node.textContent = String(text);
    return node;
  }

  function heartIcon() {
    var svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("fill", "none");
    svg.setAttribute("stroke", "currentColor");
    svg.setAttribute("stroke-width", "1.8");
    svg.setAttribute("stroke-linecap", "round");
    svg.setAttribute("stroke-linejoin", "round");
    svg.setAttribute("aria-hidden", "true");
    var path = document.createElementNS("http://www.w3.org/2000/svg", "path");
    path.setAttribute(
      "d",
      "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z"
    );
    svg.appendChild(path);
    return svg;
  }

  /* The price block, exactly as the compiled card
     renders it: struck regular price beside the sale
     price inside the window, then the tax note. */
  function priceBlock(p) {
    var block = h("p", "km-price price");
    if (fmt.saleActive(p)) {
      var regular = h("span", "km-regular-price regular-price", fmt.price(p.regular_price_yen));
      block.appendChild(regular);
      block.appendChild(document.createTextNode(" "));
    }
    block.appendChild(h("span", "km-price-value", fmt.price(p.price_yen)));
    block.appendChild(h("span", "km-tax-note tax-note", "(税込)"));
    return block;
  }

  function badgeEl(p) {
    var badge = fmt.badge(p);
    if (!badge) return null;
    return h("span", "km-badge badge " + badge.kind, badge.text);
  }

  function emptyState(text) {
    return h("p", "km-empty", text);
  }

  function errorState(text) {
    var node = h("p", "km-error", text);
    node.setAttribute("role", "alert");
    return node;
  }

  /* One product card, built from an API product. The
     add-to-cart and wishlist elements are the platform
     components themselves, fed the already-loaded
     product so no second fetch happens. */
  function productCard(p, options) {
    options = options || {};
    var card = h("article", "km-card product-card");
    var media = h("a", "km-card-media");
    media.setAttribute("href", "/products/" + p.id);
    var img = h("img", "km-card-image");
    img.setAttribute("src", p.thumb_url);
    img.setAttribute("alt", p.name);
    img.setAttribute("loading", "lazy");
    img.setAttribute("decoding", "async");
    img.addEventListener("error", function () {
      if (img.getAttribute("src") !== p.image_url) {
        img.setAttribute("src", p.image_url);
      }
    });
    media.appendChild(img);
    card.appendChild(media);

    var badge = badgeEl(p);
    if (badge) {
      var badges = h("div", "km-badges badges");
      badges.appendChild(badge);
      card.appendChild(badges);
    }

    var name = h("h3", "km-card-name");
    var nameLink = h("a", null, p.name);
    nameLink.setAttribute("href", "/products/" + p.id);
    name.appendChild(nameLink);
    card.appendChild(name);

    var rating = fmt.ratingText(p);
    if (rating) card.appendChild(h("p", "km-rating rating", rating));
    card.appendChild(priceBlock(p));
    if (p.tax_class_label) {
      var taxChip = h("span", "km-tax-chip tax-chip", p.tax_class_label);
      var taxRow = h("p", "km-card-tax card-tax");
      taxRow.appendChild(taxChip);
      card.appendChild(taxRow);
    }

    var actions = h("div", "km-card-actions card-cart");
    var add = document.createElement("kaimoru-add-to-cart");
    add.setAttribute("product-id", String(p.id));
    add.product = p;
    actions.appendChild(add);
    if (options.wishlist !== "off") {
      var toggle = document.createElement("kaimoru-wishlist-toggle");
      toggle.setAttribute("product-id", String(p.id));
      actions.appendChild(toggle);
    }
    card.appendChild(actions);
    return card;
  }

  var el = {
    h: h,
    heartIcon: heartIcon,
    priceBlock: priceBlock,
    badge: badgeEl,
    productCard: productCard,
    emptyState: emptyState,
    errorState: errorState,
  };

  window.Kaimoru = {
    api: api,
    cart: cart,
    fmt: fmt,
    el: el,
    settings: settings,
    pageData: pageData,
    reportError: reportError,
    version: 1,
  };

  // -----------------------------------------------------
  // Components (§A.4): light DOM, no shadow DOM, so theme
  // CSS and the documented custom properties reach them.
  // Every component renders loading / empty / error
  // states and prefers the embedded page data when the
  // slot matches, fetching otherwise (SDK-6).
  // -----------------------------------------------------
  function defineElement(name, ctor) {
    if (window.customElements && !window.customElements.get(name)) {
      window.customElements.define(name, ctor);
    }
  }

  function embeddedProductFor(id) {
    var detail = embedded("product");
    if (detail && detail.id === id) return detail;
    return null;
  }

  function loadDetail(id) {
    var hit = embeddedProductFor(id);
    if (hit) return Promise.resolve({ ok: true, status: 200, data: hit });
    return api.getProduct(id);
  }

  var ADD_ERROR_TEXT = {
    sold_out: "売り切れのため追加できません",
    insufficient_stock: "在庫が不足しています",
    product_not_found: "商品が見つかりませんでした",
    invalid_quantity: "数量が正しくありません",
  };

  class KaimoruProductGrid extends HTMLElement {
    connectedCallback() {
      var self = this;
      this.replaceChildren(h("p", "km-loading", "商品を読み込んでいます…"));
      this.resolveProducts()
        .then(function (products) {
          self.renderProducts(products);
        })
        .catch(function (err) {
          reportError("product-grid: " + (err && err.message), err && err.stack);
          self.replaceChildren(errorState("商品を読み込めませんでした"));
        });
    }
    resolveProducts() {
      var source = this.getAttribute("source") || "newest";
      var count = parseInt(this.getAttribute("count") || "8", 10) || 8;
      if (pageSlot() === "home" && source === "newest") {
        var home = embedded("products");
        if (Array.isArray(home)) return Promise.resolve(home.slice(0, count));
      }
      if (pageSlot() === "search" && source === "search") {
        var found = embedded("products");
        if (Array.isArray(found)) return Promise.resolve(found.slice(0, count));
      }
      if (source === "ranking") {
        return api.ranking(count).then(unwrapList);
      }
      if (source === "category") {
        return api
          .searchProducts({ category: this.getAttribute("category") || "", page: 1 })
          .then(unwrapList)
          .then(sliceTo(count));
      }
      if (source === "search") {
        return api
          .searchProducts({ q: this.getAttribute("q") || "", page: 1 })
          .then(unwrapList)
          .then(sliceTo(count));
      }
      if (source === "manual") {
        var ids = (this.getAttribute("ids") || "")
          .split(",")
          .map(function (s) { return parseInt(s.trim(), 10); })
          .filter(function (n) { return n > 0; });
        return Promise.all(
          ids.map(function (id) {
            return api.getProduct(id).then(function (r) {
              return r.ok ? r.data : null;
            });
          })
        ).then(function (list) {
          return list.filter(Boolean).slice(0, count);
        });
      }
      return api
        .searchProducts({ sort: "new", page: 1 })
        .then(unwrapList)
        .then(sliceTo(count));
    }
    renderProducts(products) {
      this.replaceChildren();
      if (!products.length) {
        this.appendChild(emptyState("商品がありません"));
        return;
      }
      var grid = h("div", "km-grid product-grid");
      var wishlist = this.getAttribute("wishlist");
      products.forEach(function (p) {
        grid.appendChild(el.productCard(p, { wishlist: wishlist }));
      });
      this.appendChild(grid);
    }
  }

  function unwrapList(r) {
    if (!r.ok) throw new Error("api " + r.error);
    return r.data.products || [];
  }
  function sliceTo(count) {
    return function (list) {
      return list.slice(0, count);
    };
  }

  class KaimoruProductCard extends HTMLElement {
    connectedCallback() {
      var self = this;
      var id = parseInt(this.getAttribute("product-id") || "0", 10);
      if (this.product) {
        this.replaceChildren(el.productCard(this.product, { wishlist: this.getAttribute("wishlist") }));
        return;
      }
      if (!id) return;
      loadDetail(id).then(function (r) {
        if (!r.ok) {
          self.replaceChildren(errorState("商品を読み込めませんでした"));
          return;
        }
        self.replaceChildren(
          el.productCard(r.data, { wishlist: self.getAttribute("wishlist") })
        );
      });
    }
  }

  class KaimoruPrice extends HTMLElement {
    connectedCallback() {
      var self = this;
      var id = parseInt(this.getAttribute("product-id") || "0", 10);
      if (!id) return;
      loadDetail(id).then(function (r) {
        if (!r.ok) return;
        var p = r.data;
        self.replaceChildren(el.priceBlock(p));
        if (p.tax_class_note) {
          self.appendChild(h("p", "km-tax-class-note tax-note", p.tax_class_note));
        }
        var points = fmt.pointsEarn(p);
        if (points !== null && points > 0) {
          var note = h("p", "km-points-note points-note");
          note.appendChild(document.createTextNode("購入で "));
          note.appendChild(h("strong", null, points + " ポイント"));
          note.appendChild(document.createTextNode(" 獲得できます"));
          self.appendChild(note);
        }
      });
    }
  }

  class KaimoruAddToCart extends HTMLElement {
    connectedCallback() {
      var self = this;
      this.productId = parseInt(this.getAttribute("product-id") || "0", 10);
      var variantAttr = this.getAttribute("variant-id");
      this.variantId = variantAttr ? parseInt(variantAttr, 10) : null;
      if (this.product) {
        this.renderFor(this.product, null);
        return;
      }
      if (!this.productId) return;
      loadDetail(this.productId).then(function (r) {
        if (!r.ok) {
          self.replaceChildren(errorState("読み込めませんでした"));
          return;
        }
        self.renderFor(r.data, r.data.variants || null);
      });
    }
    detailLink() {
      var link = h("a", "km-add-to-cart add-to-cart-link", "詳細を見る");
      link.setAttribute("href", "/products/" + this.productId);
      return link;
    }
    renderFor(p, variants) {
      this.replaceChildren();
      if (variants && variants.length) {
        if (this.variantId === null) {
          if (variants.length === 1) {
            this.variantId = variants[0].id;
          } else {
            this.appendChild(this.detailLink());
            return;
          }
        }
        var chosen = variants.filter(
          function (v) { return v.id === this.variantId; },
          this
        );
        var variant = null;
        for (var i = 0; i < variants.length; i++) {
          if (variants[i].id === this.variantId) variant = variants[i];
        }
        void chosen;
        if (!variant || !variant.purchasable) {
          this.appendChild(this.soldOutButton());
          return;
        }
      } else if (p.has_variants && this.variantId === null) {
        this.appendChild(this.detailLink());
        return;
      } else if (!p.purchasable) {
        this.appendChild(this.soldOutButton());
        return;
      }
      var button = h("button", "km-add-to-cart add-to-cart-button", "カートに入れる");
      button.setAttribute("type", "button");
      var self = this;
      button.addEventListener("click", function () {
        self.submit(button);
      });
      this.appendChild(button);
      this.appendChild(h("span", "km-add-status"));
    }
    soldOutButton() {
      var button = h("button", "km-add-to-cart add-to-cart-button", "売り切れ");
      button.setAttribute("type", "button");
      button.disabled = true;
      return button;
    }
    submit(button) {
      var self = this;
      var status = this.querySelector(".km-add-status");
      button.disabled = true;
      var original = button.textContent;
      button.textContent = "追加中…";
      if (status) status.textContent = "";
      var qty = parseInt(this.getAttribute("quantity") || "1", 10) || 1;
      cart.add(this.productId, this.variantId, qty).then(function (r) {
        button.disabled = false;
        if (r.ok) {
          button.textContent = "カートに追加しました";
          setTimeout(function () {
            button.textContent = original;
          }, 1600);
        } else {
          button.textContent = original;
          if (status) {
            status.textContent =
              ADD_ERROR_TEXT[r.error] || "追加できませんでした";
          }
          if (r.error === "network_error") {
            reportError("add-to-cart network error");
          }
        }
      });
    }
  }

  class KaimoruCartCount extends HTMLElement {
    connectedCallback() {
      var self = this;
      this.onChanged = function (event) {
        if (event.detail) self.render(event.detail.item_count);
      };
      window.addEventListener("kaimoru:cart-changed", this.onChanged);
      cart.view().then(function (r) {
        if (r.ok) self.render(r.data.item_count);
      });
    }
    disconnectedCallback() {
      window.removeEventListener("kaimoru:cart-changed", this.onChanged);
    }
    render(count) {
      this.replaceChildren(h("span", "km-cart-count", String(count)));
      this.setAttribute("data-count", String(count));
      if (count === 0) this.setAttribute("hidden", "");
      else this.removeAttribute("hidden");
    }
  }

  class KaimoruCartDrawer extends HTMLElement {
    connectedCallback() {
      var self = this;
      this.toggleButton = h("button", "km-drawer-toggle", "カートを見る");
      this.toggleButton.setAttribute("type", "button");
      this.panel = h("div", "km-drawer");
      this.panel.hidden = true;
      var header = h("div", "km-drawer-header");
      header.appendChild(h("span", "km-drawer-title", "カート"));
      var close = h("button", "km-drawer-close", "×");
      close.setAttribute("type", "button");
      close.setAttribute("aria-label", "閉じる");
      close.addEventListener("click", function () {
        self.panel.hidden = true;
      });
      header.appendChild(close);
      this.body = h("div", "km-drawer-body");
      this.panel.appendChild(header);
      this.panel.appendChild(this.body);
      this.toggleButton.addEventListener("click", function () {
        self.panel.hidden = false;
        self.refresh();
      });
      this.body.addEventListener("click", function (event) {
        var target = event.target.closest("[data-action]");
        if (!target || target.disabled) return;
        var variantId = parseInt(target.getAttribute("data-variant"), 10);
        var action = target.getAttribute("data-action");
        if (action === "remove") self.mutate(cart.remove(variantId));
        if (action === "inc") {
          var qty = parseInt(target.getAttribute("data-qty"), 10) + 1;
          self.mutate(cart.update(variantId, qty));
        }
        if (action === "dec") {
          var down = parseInt(target.getAttribute("data-qty"), 10) - 1;
          if (down >= 1) self.mutate(cart.update(variantId, down));
        }
      });
      this.replaceChildren(this.toggleButton, this.panel);
    }
    mutate(promise) {
      var buttons = this.body.querySelectorAll("button");
      buttons.forEach(function (b) { b.disabled = true; });
      var self = this;
      promise.then(function (r) {
        if (r.ok) self.renderCart(r.data);
        else self.refresh();
      });
    }
    refresh() {
      var self = this;
      cart.view().then(function (r) {
        if (r.ok) self.renderCart(r.data);
      });
    }
    renderCart(data) {
      this.body.replaceChildren();
      if (!data.lines || !data.lines.length) {
        this.body.appendChild(emptyState("カートは空です"));
        return;
      }
      var self = this;
      data.lines.forEach(function (item) {
        var line = h("div", "km-drawer-line");
        var name = item.name;
        if (item.variant_label) {
          name += "（" + item.variant_label + "）";
        }
        line.appendChild(h("span", "km-line-name", name));
        line.appendChild(
          h("span", "km-line-unit", fmt.price(item.unit_price_yen) + " × " + item.quantity)
        );
        var controls = h("span", "km-line-controls");
        var dec = h("button", "km-qty-dec", "−");
        dec.setAttribute("type", "button");
        dec.setAttribute("data-action", "dec");
        dec.setAttribute("data-variant", String(item.variant_id));
        dec.setAttribute("data-qty", String(item.quantity));
        if (item.quantity <= 1) dec.disabled = true;
        var inc = h("button", "km-qty-inc", "＋");
        inc.setAttribute("type", "button");
        inc.setAttribute("data-action", "inc");
        inc.setAttribute("data-variant", String(item.variant_id));
        inc.setAttribute("data-qty", String(item.quantity));
        var remove = h("button", "km-line-remove", "削除");
        remove.setAttribute("type", "button");
        remove.setAttribute("data-action", "remove");
        remove.setAttribute("data-variant", String(item.variant_id));
        controls.appendChild(dec);
        controls.appendChild(inc);
        controls.appendChild(remove);
        line.appendChild(controls);
        line.appendChild(h("span", "km-line-total", fmt.price(item.line_total_yen)));
        self.body.appendChild(line);
      });
      var totals = h("div", "km-drawer-totals");
      function row(label, value) {
        var r = h("p", "km-total-row");
        r.appendChild(h("span", "km-total-label", label));
        r.appendChild(h("span", "km-total-value", fmt.price(value)));
        return r;
      }
      totals.appendChild(row("小計", data.subtotal_yen));
      totals.appendChild(row("送料", data.shipping_yen));
      totals.appendChild(row("合計", data.total_yen));
      var links = h("div", "km-drawer-links");
      var cartLink = h("a", "km-cart-link", "カートを見る");
      cartLink.setAttribute("href", "/cart");
      var checkoutLink = h("a", "km-checkout-link", "レジに進む");
      checkoutLink.setAttribute("href", "/checkout");
      links.appendChild(cartLink);
      links.appendChild(checkoutLink);
      totals.appendChild(links);
      this.body.appendChild(totals);
    }
  }

  class KaimoruWishlistToggle extends HTMLElement {
    connectedCallback() {
      var self = this;
      this.productId = parseInt(this.getAttribute("product-id") || "0", 10);
      if (!this.productId) return;
      var detail = embedded("product");
      if (
        pageSlot() === "product" &&
        detail &&
        detail.id === this.productId &&
        typeof embedded("in_wishlist") === "boolean"
      ) {
        this.renderMember(embedded("in_wishlist"));
        return;
      }
      api.wishlist().then(function (r) {
        if (r.status === 401) {
          self.renderGuest();
          return;
        }
        if (r.ok) {
          self.renderMember((r.data.product_ids || []).indexOf(self.productId) >= 0);
          return;
        }
        self.renderGuest();
      });
    }
    renderGuest() {
      var link = h("a", "km-wishlist-toggle favorite-toggle favorite-toggle-guest");
      link.setAttribute("href", "/login?next=/products/" + this.productId + "&from=favorite");
      link.setAttribute("aria-label", "お気に入りに追加");
      link.setAttribute("title", "お気に入りへの追加にはログインが必要です");
      link.appendChild(heartIcon());
      link.appendChild(h("span", "favorite-label", "お気に入りに追加"));
      this.replaceChildren(link);
    }
    renderMember(favorited) {
      var self = this;
      var button = h(
        "button",
        "km-wishlist-toggle favorite-button" + (favorited ? " is-favorite" : "")
      );
      button.setAttribute("type", "button");
      button.setAttribute("aria-pressed", favorited ? "true" : "false");
      button.setAttribute(
        "aria-label",
        favorited ? "お気に入りから削除" : "お気に入りに追加"
      );
      button.appendChild(heartIcon());
      button.appendChild(
        h("span", "favorite-label", favorited ? "お気に入りから削除" : "お気に入りに追加")
      );
      button.addEventListener("click", function () {
        button.disabled = true;
        api.wishlistToggle(self.productId).then(function (r) {
          if (r.ok) self.renderMember(r.data.in_wishlist);
          else {
            button.disabled = false;
            reportError("wishlist toggle failed: " + r.error);
          }
        });
      });
      this.replaceChildren(button);
    }
  }

  class KaimoruRecentlyViewed extends HTMLElement {
    connectedCallback() {
      var items = embedded("recently_viewed");
      if (!Array.isArray(items) || !items.length) {
        this.replaceChildren();
        return;
      }
      var count = parseInt(this.getAttribute("count") || "8", 10) || 8;
      var wrap = h("div", "km-recently-viewed");
      wrap.appendChild(h("h2", "km-rail-title", "最近見た商品"));
      var grid = h("div", "km-grid product-grid");
      var wishlist = this.getAttribute("wishlist");
      items.slice(0, count).forEach(function (p) {
        grid.appendChild(el.productCard(p, { wishlist: wishlist }));
      });
      wrap.appendChild(grid);
      this.replaceChildren(wrap);
    }
  }

  defineElement("kaimoru-product-grid", KaimoruProductGrid);
  defineElement("kaimoru-product-card", KaimoruProductCard);
  defineElement("kaimoru-price", KaimoruPrice);
  defineElement("kaimoru-add-to-cart", KaimoruAddToCart);
  defineElement("kaimoru-cart-count", KaimoruCartCount);
  defineElement("kaimoru-cart-drawer", KaimoruCartDrawer);
  defineElement("kaimoru-wishlist-toggle", KaimoruWishlistToggle);
  defineElement("kaimoru-recently-viewed", KaimoruRecentlyViewed);
})();

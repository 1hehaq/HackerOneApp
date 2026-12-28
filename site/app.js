(function () {
  "use strict";

  var root = document.documentElement;
  var STORAGE_KEY = "h1-theme";
  var media = window.matchMedia("(prefers-color-scheme: dark)");
  var themeMeta = document.querySelector('meta[name="theme-color"]');
  var themeButtons = Array.prototype.slice.call(document.querySelectorAll("[data-theme-set]"));

  var canvas = document.getElementById("dither");
  var ctx = canvas ? canvas.getContext("2d") : null;
  var ditherFrame = 0;

  // Coverage field: a soft bloom behind the hero copy, a faint ambient floor,
  // and a secondary bloom behind the hero media. All fall to zero well before
  // the edges so text sections sit on clean void.
  function lum(u, v) {
    var d1 = Math.hypot((u - 0.26) * 1.05, (v - 0.3) * 1.4);
    var core = Math.pow(Math.max(0, 1 - d1), 1.5) * 0.46;
    var ambient = Math.max(0, 1 - Math.hypot((u - 0.2) * 0.9, (v - 0.25) * 1.0) * 1.25) * 0.115;
    var d2 = Math.hypot((u - 0.76) * 1.0, (v - 0.42) * 0.85);
    var bloom2 = Math.pow(Math.max(0, 1 - d2), 2.2) * 0.14;
    return Math.min(1, Math.max(0, core + ambient + bloom2));
  }

  function drawDither() {
    if (!canvas || !ctx) return;
    var dpr = Math.min(window.devicePixelRatio || 1, 2);
    var w = window.innerWidth;
    var h = window.innerHeight;
    canvas.width = Math.max(1, Math.round(w * dpr));
    canvas.height = Math.max(1, Math.round(h * dpr));
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    var dark = root.getAttribute("data-theme") !== "light";
    var rgb = dark ? "255,255,255" : "10,10,10";
    var cell = 4;
    var gamma = dark ? 0.75 : 0.62;
    var rmax = dark ? 0.48 : 0.46;
    var alpha = dark ? 0.62 : 0.4;
    var rows = Math.ceil(h / cell);
    var cols = Math.ceil(w / cell);
    ctx.fillStyle = "rgba(" + rgb + "," + alpha + ")";

    for (var gy = 0; gy < rows; gy++) {
      for (var gx = 0; gx < cols; gx++) {
        var u = (gx + 0.5) * cell / w;
        var v = (gy + 0.5) * cell / h;
        var t = Math.pow(lum(u, v), gamma);
        if (t <= 0.012) continue;
        // Dot area proportional to brightness: radius = sqrt(coverage) * Rmax.
        var radius = Math.sqrt(t) * rmax * cell;
        if (radius < 0.18) continue;
        ctx.beginPath();
        ctx.arc((gx + 0.5) * cell, (gy + 0.5) * cell, radius, 0, Math.PI * 2);
        ctx.fill();
      }
    }
  }

  function scheduleDither() {
    if (ditherFrame) return;
    ditherFrame = window.requestAnimationFrame(function () {
      ditherFrame = 0;
      drawDither();
    });
  }

  function currentPref() {
    var p = root.getAttribute("data-theme-pref");
    return p === "light" || p === "system" ? p : "dark";
  }

  function resolveDark(pref) {
    return pref === "system" ? media.matches : pref === "dark";
  }

  function applyTheme(pref, persist) {
    var dark = resolveDark(pref);
    root.setAttribute("data-theme", dark ? "dark" : "light");
    root.setAttribute("data-theme-pref", pref);
    if (themeMeta) themeMeta.setAttribute("content", dark ? "#050505" : "#F4F4F4");
    themeButtons.forEach(function (btn) {
      btn.setAttribute("aria-pressed", btn.getAttribute("data-theme-set") === pref ? "true" : "false");
    });
    if (persist) {
      try {
        localStorage.setItem(STORAGE_KEY, pref);
      } catch (e) {}
    }
    drawDither();
  }

  themeButtons.forEach(function (btn) {
    btn.addEventListener("click", function () {
      applyTheme(btn.getAttribute("data-theme-set"), true);
    });
  });

  function onSystemChange() {
    if (currentPref() === "system") applyTheme("system", false);
  }

  if (media.addEventListener) {
    media.addEventListener("change", onSystemChange);
  } else if (media.addListener) {
    media.addListener(onSystemChange);
  }

  window.addEventListener("resize", scheduleDither, { passive: true });

  var live = document.getElementById("live-region");

  function announce(message) {
    if (!live) return;
    live.textContent = "";
    window.setTimeout(function () {
      live.textContent = message;
    }, 30);
  }

  function copyText(text) {
    if (navigator.clipboard && navigator.clipboard.writeText) {
      return navigator.clipboard.writeText(text);
    }
    return new Promise(function (resolve, reject) {
      var ta = document.createElement("textarea");
      ta.value = text;
      ta.setAttribute("readonly", "");
      ta.className = "copy-proxy";
      document.body.appendChild(ta);
      ta.select();
      try {
        if (document.execCommand("copy")) resolve();
        else reject(new Error("copy failed"));
      } catch (err) {
        reject(err);
      } finally {
        document.body.removeChild(ta);
      }
    });
  }

  Array.prototype.slice.call(document.querySelectorAll("[data-copy]")).forEach(function (btn) {
    var textEl = btn.querySelector(".copy-text");
    var original = textEl ? textEl.textContent : "";
    var timer = 0;
    btn.addEventListener("click", function () {
      var value = btn.getAttribute("data-copy") || "";
      copyText(value).then(function () {
        btn.setAttribute("data-copied", "true");
        if (textEl) textEl.textContent = "Copied";
        announce("Copied to clipboard");
        window.clearTimeout(timer);
        timer = window.setTimeout(function () {
          btn.removeAttribute("data-copied");
          if (textEl) textEl.textContent = original;
        }, 1800);
      }).catch(function () {
        announce("Copy failed. Select the text and copy manually.");
      });
    });
  });

  var lightbox = document.getElementById("lightbox");
  var lightboxImg = document.getElementById("lightbox-img");
  var lightboxCaption = document.getElementById("lightbox-caption");
  var lightboxClose = lightbox ? lightbox.querySelector(".lightbox-close") : null;
  var lastTrigger = null;

  function openLightbox(btn) {
    if (!lightbox || !lightboxImg) return;
    var full = btn.getAttribute("data-full");
    var caption = btn.getAttribute("data-caption") || "";
    var img = btn.querySelector("img");
    lightboxImg.setAttribute("src", full);
    lightboxImg.setAttribute("alt", img ? img.getAttribute("alt") : caption);
    if (lightboxCaption) lightboxCaption.textContent = caption;
    lastTrigger = btn;
    if (typeof lightbox.showModal === "function") {
      lightbox.showModal();
    } else {
      lightbox.setAttribute("open", "");
    }
  }

  function closeLightbox() {
    if (!lightbox) return;
    if (typeof lightbox.close === "function" && lightbox.open) {
      lightbox.close();
    } else {
      lightbox.removeAttribute("open");
    }
  }

  Array.prototype.slice.call(document.querySelectorAll(".shot-btn")).forEach(function (btn) {
    btn.addEventListener("click", function () {
      openLightbox(btn);
    });
  });

  if (lightboxClose) lightboxClose.addEventListener("click", closeLightbox);

  if (lightbox) {
    lightbox.addEventListener("click", function (e) {
      if (e.target === lightbox) closeLightbox();
    });
    lightbox.addEventListener("close", function () {
      if (lastTrigger) lastTrigger.focus();
    });
  }

  var header = document.querySelector(".site-header");
  var menuBtn = document.querySelector(".menu-btn");
  var mobileMenu = document.getElementById("mobile-menu");

  function setMenu(open) {
    if (!menuBtn || !mobileMenu) return;
    menuBtn.setAttribute("aria-expanded", open ? "true" : "false");
    menuBtn.setAttribute("aria-label", open ? "Close menu" : "Open menu");
    if (open) mobileMenu.removeAttribute("hidden");
    else mobileMenu.setAttribute("hidden", "");
  }

  if (menuBtn && mobileMenu) {
    menuBtn.addEventListener("click", function () {
      setMenu(menuBtn.getAttribute("aria-expanded") !== "true");
    });
    mobileMenu.addEventListener("click", function (e) {
      if (e.target.closest("a")) setMenu(false);
    });
    document.addEventListener("keydown", function (e) {
      if (e.key === "Escape" && menuBtn.getAttribute("aria-expanded") === "true") {
        setMenu(false);
        menuBtn.focus();
      }
    });
    document.addEventListener("click", function (e) {
      if (menuBtn.getAttribute("aria-expanded") === "true" && header && !header.contains(e.target)) {
        setMenu(false);
      }
    });
    window.addEventListener("resize", function () {
      if (window.innerWidth > 900) setMenu(false);
    }, { passive: true });
  }

  applyTheme(currentPref(), false);
})();

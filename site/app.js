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

  function fract(x) {
    return x - Math.floor(x);
  }

  function smoothstep(a, b, x) {
    var t = Math.min(1, Math.max(0, (x - a) / (b - a)));
    return t * t * (3 - 2 * t);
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
    var intensity = dark ? 0.46 : 0.34;
    var fade = dark ? 0.5 : 0.55;
    var cell = 5;
    var cols = Math.ceil(w / cell);
    var rows = Math.ceil(h / cell);
    ctx.fillStyle = "rgb(" + rgb + ")";

    for (var y = 0; y < rows; y++) {
      for (var x = 0; x < cols; x++) {
        var u = (x + 0.5) / cols;
        var v = (y + 0.5) / rows;
        var grad = Math.min(1, Math.max(0, 1 - (u * 0.55 + v * 0.45)));
        var jitter = fract(Math.sin(x * 12.9898 + y * 78.233) * 43758.5453);
        var radius = (0.06 + (0.38 - 0.06) * grad) * (0.88 + 0.24 * jitter);
        var edgeDist = Math.max(Math.abs(u - 0.5), Math.abs(v - 0.5)) * 2;
        var edge = 1 - fade * smoothstep(0.58, 1.0, edgeDist);
        var alpha = Math.min(1, Math.max(0, intensity * edge));
        if (alpha < 0.02) continue;
        ctx.globalAlpha = alpha;
        ctx.beginPath();
        ctx.arc((x + 0.5) * cell, (y + 0.5) * cell, radius * cell * 0.86, 0, Math.PI * 2);
        ctx.fill();
      }
    }
    ctx.globalAlpha = 1;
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

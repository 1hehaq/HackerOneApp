(function () {
  "use strict";

  var canvas = document.getElementById("dither");
  var ctx = canvas ? canvas.getContext("2d") : null;
  var ditherFrame = 0;

  // Coverage field: a bloom rising behind the lockup and lead, falling to
  // nothing before the ink field's mask ends.
  function lum(u, v) {
    var d1 = Math.hypot((u - 0.24) * 1.05, (v - 0.42) * 1.35);
    var core = Math.pow(Math.max(0, 1 - d1), 1.5) * 0.5;
    var ambient = Math.max(0, 1 - Math.hypot((u - 0.2) * 0.9, (v - 0.35) * 1.0) * 1.2) * 0.12;
    return Math.min(1, Math.max(0, core + ambient));
  }

  function drawDither() {
    if (!canvas || !ctx) return;
    var dpr = Math.min(window.devicePixelRatio || 1, 2);
    var w = canvas.clientWidth || window.innerWidth;
    var h = canvas.clientHeight || 800;
    canvas.width = Math.max(1, Math.round(w * dpr));
    canvas.height = Math.max(1, Math.round(h * dpr));
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    var cell = 4;
    var gamma = 0.72;
    var rmax = 0.46;
    var alpha = 0.24;
    var rows = Math.ceil(h / cell);
    var cols = Math.ceil(w / cell);
    ctx.fillStyle = "rgba(255,255,255," + alpha + ")";

    for (var gy = 0; gy < rows; gy++) {
      for (var gx = 0; gx < cols; gx++) {
        var u = (gx + 0.5) * cell / w;
        var v = (gy + 0.5) * cell / h;
        var t = Math.pow(lum(u, v), gamma);
        if (t <= 0.012) continue;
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
      ta.style.position = "fixed";
      ta.style.opacity = "0";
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
    var textEl = btn.querySelector(".copy");
    var original = textEl ? textEl.textContent : "copy";
    var timer = 0;
    btn.addEventListener("click", function () {
      var value = btn.getAttribute("data-copy") || "";
      copyText(value).then(function () {
        btn.setAttribute("data-copied", "true");
        if (textEl) textEl.textContent = "copied";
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

  // download target tabs
  var tabs = Array.prototype.slice.call(document.querySelectorAll('.tabs [role="tab"]'));
  function selectTab(tab) {
    tabs.forEach(function (t) {
      var selected = t === tab;
      t.setAttribute("aria-selected", selected ? "true" : "false");
      t.tabIndex = selected ? 0 : -1;
      var pane = document.getElementById(t.getAttribute("data-target"));
      if (pane) pane.hidden = !selected;
    });
  }
  tabs.forEach(function (tab, i) {
    tab.addEventListener("click", function () {
      selectTab(tab);
    });
    tab.addEventListener("keydown", function (e) {
      var dir = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
      if (!dir) return;
      e.preventDefault();
      var next = tabs[(i + dir + tabs.length) % tabs.length];
      selectTab(next);
      next.focus();
    });
  });

  drawDither();
})();

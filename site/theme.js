(function () {
  var pref = "dark";
  try {
    var stored = localStorage.getItem("h1-theme");
    if (stored === "dark" || stored === "light" || stored === "system") pref = stored;
  } catch (e) {}
  var dark = pref === "system"
    ? window.matchMedia("(prefers-color-scheme: dark)").matches
    : pref === "dark";
  var root = document.documentElement;
  root.setAttribute("data-theme", dark ? "dark" : "light");
  root.setAttribute("data-theme-pref", pref);
})();

/* Algo Basics — tiny progressive-enhancement layer.
   Everything works without this file; it only adds: theme toggle,
   sidebar collapse, and the bidi-kit audit hook. */
(function () {
  "use strict";

  document.addEventListener("click", function (e) {
    var btn = e.target.closest("[data-action]");
    if (!btn) return;
    var root = document.documentElement;

    if (btn.dataset.action === "toggle-theme") {
      var next = root.dataset.theme === "dark" ? "light" : "dark";
      root.dataset.theme = next;
      try { localStorage.setItem("ab-theme", next); } catch (_) {}
    }

    if (btn.dataset.action === "toggle-sidebar") {
      var collapsed = root.dataset.sidebar === "collapsed";
      root.dataset.sidebar = collapsed ? "open" : "collapsed";
      btn.setAttribute("aria-expanded", collapsed ? "true" : "false");
      try { localStorage.setItem("ab-sidebar", root.dataset.sidebar); } catch (_) {}
    }
  });

  // bidi-kit is vendored and loaded with defer; it handles dynamic/user text.
  // The audit run is opt-in: append ?bididebug to the URL.
  window.addEventListener("load", function () {
    if (!window.bidiKit || location.search.indexOf("bididebug") === -1) return;
    try {
      var report = window.bidiKit.audit(document.body);
      console.info("[bidi-kit audit]", report);
    } catch (err) {
      console.warn("[bidi-kit audit] failed", err);
    }
  });
})();

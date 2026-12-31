// Loaded synchronously on tool pages, before the first paint.
(() => {
  const key = "dev-toolbox.tools-theme.v1";
  const root = document.documentElement;
  const zh = root.lang === "zh-CN";
  let current = "light";
  try {
    if (localStorage.getItem(key) === "dark") current = "dark";
  } catch {
  }
  function apply(theme) {
    current = theme === "dark" ? "dark" : "light";
    root.dataset.toolsTheme = current;
    document.querySelector('meta[name="color-scheme"]').content = current;
    document.querySelector('meta[name="theme-color"]').content = current === "dark" ? "#151b19" : "#ffffff";
    const button = document.getElementById("tools-theme-toggle");
    if (button) {
      button.textContent = current === "dark" ? zh ? "☀ 浅色模式" : "☀ Light mode" : zh ? "☾ 暗黑模式" : "☾ Dark mode";
      button.setAttribute("aria-pressed", String(current === "dark"));
    }
    document.dispatchEvent(new Event("tools-theme-change"));
  }
  apply(current);
  document.addEventListener("DOMContentLoaded", () => {
    apply(current);
    document.getElementById("tools-theme-toggle").addEventListener("click", () => {
      apply(current === "dark" ? "light" : "dark");
      try {
        localStorage.setItem(key, current);
      } catch {
      }
    });
  });
  window.addEventListener("storage", (event) => {
    if (event.key === key || event.key === null) apply(event.newValue);
  });
})();

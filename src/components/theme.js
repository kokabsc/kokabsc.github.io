// Dark until the reader picks a theme, then remembers the choice.
(() => {
  const root = document.documentElement;
  // Storage throws when the browser blocks site data; the button still works then.
  const saved = () => {
    try {
      return localStorage.getItem("theme");
    } catch {
      return null;
    }
  };
  const save = (theme) => {
    try {
      localStorage.setItem("theme", theme);
    } catch {}
  };
  const label = () => {
    const other = root.dataset.theme === "dark" ? "light" : "dark";
    const button = document.querySelector(".theme-toggle");
    button?.setAttribute("aria-label", `Switch to ${other} mode`);
    button?.setAttribute("title", `Switch to ${other} mode`);
  };
  const apply = () => {
    root.dataset.theme = saved() ?? "dark";
    label();
  };

  apply();
  addEventListener("storage", apply);
  addEventListener("DOMContentLoaded", () => {
    label();
    document.querySelector(".theme-toggle").addEventListener("click", () => {
      root.dataset.theme = root.dataset.theme === "dark" ? "light" : "dark";
      save(root.dataset.theme);
      label();
    });
  });
})();

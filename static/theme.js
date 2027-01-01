// Loaded synchronously in <head>, so the saved theme applies before the first paint.
(() => {
  const STORAGE_KEY = "cyntler-theme";
  const root = document.documentElement;

  const readTheme = () => {
    try {
      return localStorage.getItem(STORAGE_KEY);
    } catch {
      return null; // Storage can be blocked. Follow the system then.
    }
  };

  const saveTheme = theme => {
    try {
      localStorage.setItem(STORAGE_KEY, theme);
    } catch {}
  };

  const updateSwitcher = () => {
    const radio = document.querySelector(`input[name="theme"][value="${root.dataset.theme}"]`);
    if (radio) radio.checked = true;
  };

  // The browser UI color comes from two <meta> tags, one per color scheme.
  const updateBrowserColor = () => {
    const { theme } = root.dataset;
    for (const meta of document.querySelectorAll('meta[name="theme-color"]')) {
      const scheme = meta.content === "#ffffff" ? "light" : "dark";
      if (theme === "system") meta.media = `(prefers-color-scheme: ${scheme})`;
      else meta.media = theme === scheme ? "all" : "not all";
    }
  };

  const applyTheme = value => {
    root.dataset.theme = ["light", "dark"].includes(value) ? value : "system";
    updateSwitcher();
    updateBrowserColor();
  };

  applyTheme(readTheme());

  addEventListener("DOMContentLoaded", () => {
    updateSwitcher();
    document.querySelector(".themes").addEventListener("change", event => {
      applyTheme(event.target.value);
      saveTheme(root.dataset.theme);
    });
  });

  // Keep other open tabs in sync.
  addEventListener("storage", event => {
    if (event.key === STORAGE_KEY || event.key === null) applyTheme(event.newValue);
  });
})();

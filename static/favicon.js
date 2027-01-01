(() => {
  // Explicit files also cover browsers that ignore media queries in SVG favicons.
  const dark = matchMedia("(prefers-color-scheme: dark)");
  const icons = [...document.querySelectorAll('link[rel="icon"]')].map(link => [link, link.getAttribute("href")]);
  const update = () => icons.forEach(([link, href]) => {
    const next = dark.matches ? href.replace("/favicon", "/favicon-white") : href;
    if (link.getAttribute("href") !== next) link.setAttribute("href", next);
  });
  update();
  dark.addEventListener("change", update);
})();

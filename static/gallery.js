(() => {
  const viewer = document.querySelector(".viewer");
  if (!viewer?.showModal) return;

  const image = new Image();
  const caption = viewer.querySelector("figcaption");
  const next = viewer.querySelector(".next");
  const prev = viewer.querySelector(".prev");
  caption.before(image);

  let group = [];
  let index = 0;
  let start;

  function show(position) {
    index = (position + group.length) % group.length;
    const link = group[index];
    const thumb = link.querySelector("img");
    const count = group.length > 1 ? (index + 1) + " / " + group.length : "";
    image.alt = thumb.alt;
    image.src = link.href;
    caption.textContent = [thumb.title, count].filter(Boolean).join("  ·  ");
    next.hidden = prev.hidden = group.length === 1;
  }

  for (const photos of document.querySelectorAll(".prose .photos")) {
    const links = Array.from(photos.querySelectorAll(".enlarge"));
    links.forEach((link, i) => {
      link.setAttribute("aria-haspopup", "dialog");
      link.addEventListener("click", event => {
        if (event.metaKey || event.ctrlKey || event.altKey || event.shiftKey) return;
        event.preventDefault();
        group = links;
        show(i);
        viewer.showModal();
      });
    });
  }

  next.addEventListener("click", () => show(index + 1));
  prev.addEventListener("click", () => show(index - 1));
  viewer.querySelector(".close").addEventListener("click", () => viewer.close());
  viewer.addEventListener("click", event => {
    if (event.target === viewer) viewer.close();
  });
  viewer.addEventListener("keydown", event => {
    if (event.key === "ArrowRight") show(index + 1);
    if (event.key === "ArrowLeft") show(index - 1);
  });

  viewer.addEventListener("touchstart", event => {
    start = event.touches.length === 1 ? event.touches[0] : null;
  }, { passive: true });
  viewer.addEventListener("touchend", event => {
    if (!start) return;
    const end = event.changedTouches[0];
    const dx = end.clientX - start.clientX;
    if (Math.abs(dx) > Math.max(50, Math.abs(end.clientY - start.clientY))) {
      show(index + (dx < 0 ? 1 : -1));
    }
    start = null;
  });
})();

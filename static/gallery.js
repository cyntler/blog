(() => {
  const viewer = document.querySelector(".viewer");
  if (!viewer?.showModal) return;

  const image = new Image();
  const caption = viewer.querySelector("figcaption");
  const next = viewer.querySelector(".next");
  const prev = viewer.querySelector(".prev");
  const close = viewer.querySelector(".close");
  const root = document.documentElement;
  caption.before(image);

  let group = [];
  let index = 0;
  let start;
  let keyboard = false;

  addEventListener("pointerdown", () => {
    root.dataset.input = "pointer";
    keyboard = false;
  }, true);
  addEventListener("keydown", event => {
    if (event.key === "Tab" || event.key.startsWith("Arrow")) {
      root.dataset.input = "keyboard";
      keyboard = true;
    }
  }, true);

  function focus(element, visible) {
    if (document.activeElement === element) element.blur();
    element.focus({ preventScroll: true, focusVisible: visible });
  }

  function focusClose() {
    focus(close, keyboard);
  }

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
        keyboard = event.detail === 0;
        if (!keyboard) root.dataset.input = "pointer";
        group = links;
        show(i);
        viewer.showModal();
        focusClose();
      });
    });
  }

  next.addEventListener("click", () => show(index + 1));
  prev.addEventListener("click", () => show(index - 1));
  close.addEventListener("click", () => viewer.close());
  viewer.addEventListener("click", event => {
    if (event.target === viewer) viewer.close();
  });
  viewer.addEventListener("keydown", event => {
    if (event.key === "ArrowRight") show(index + 1);
    if (event.key === "ArrowLeft") show(index - 1);
  });
  viewer.addEventListener("close", () => {
    const link = group[index];
    if (!link) return;
    const restore = () => {
      if (keyboard) focus(link, true);
      else focus(link, false);
    };
    restore();
    requestAnimationFrame(restore);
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

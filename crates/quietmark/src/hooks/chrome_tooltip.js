// One tooltip owner for authored desktop controls, including child windows.
// The reading document keeps its own link previews and native title attributes.
(() => {
  if (window.__quietmarkChromeTooltip) return;
  window.__quietmarkChromeTooltip = true;

  const attribute = "data-qm-tooltip";
  const eligible = (button) =>
    button instanceof HTMLButtonElement && !button.closest(".markdown-body");
  const labels = new WeakMap();
  const tooltip = document.createElement("div");
  tooltip.className = "chrome-tooltip";
  tooltip.setAttribute("aria-hidden", "true");
  tooltip.hidden = true;
  document.body.append(tooltip);
  let owner = null;
  let timer = 0;

  function hide() {
    window.clearTimeout(timer);
    timer = 0;
    owner = null;
    tooltip.hidden = true;
  }

  function refreshLabel(button) {
    if (!eligible(button)) return;
    const text = button.getAttribute(attribute);
    const previous = labels.get(button);
    const name = button.getAttribute("aria-label");
    if (text && ((!name && !button.textContent.trim()) || (previous && name === previous))) {
      if (name !== text) button.setAttribute("aria-label", text);
      labels.set(button, text);
    } else if (!text && previous && name === previous) {
      button.removeAttribute("aria-label");
      labels.delete(button);
    }
    if (owner === button) {
      if (!text || button.disabled) hide();
      else if (!tooltip.hidden) show(button);
    }
  }

  function normalize(button) {
    if (!eligible(button)) return;
    const title = button.getAttribute("title");
    if (title) {
      if (button.getAttribute(attribute) !== title) button.setAttribute(attribute, title);
      // Do not allow the browser to display a second OS-styled tooltip.
      button.removeAttribute("title");
    }
    refreshLabel(button);
  }

  function scan(root) {
    if (!(root instanceof Element)) return;
    normalize(root);
    root.querySelectorAll(`button[title], button[${attribute}]`).forEach(normalize);
  }

  function target(event) {
    const button = event.target instanceof Element ? event.target.closest("button") : null;
    if (button) normalize(button);
    return eligible(button) && !button.disabled && button.hasAttribute(attribute) ? button : null;
  }

  function show(button) {
    if (owner !== button || !button.isConnected || button.disabled) return;
    tooltip.textContent = button.getAttribute(attribute) || "";
    if (!tooltip.textContent) return;
    tooltip.hidden = false;
    const rect = button.getBoundingClientRect();
    const size = tooltip.getBoundingClientRect();
    const margin = 6;
    const inside = (at, extent, room) => Math.max(margin, Math.min(at, room - extent - margin));
    // A column of buttons is named from beside it: under one is the next.
    const column = button.closest("[data-qm-tooltip-side]");
    let left;
    let top;
    if (column) {
      left = inside(column.getBoundingClientRect().right + margin, size.width, window.innerWidth);
      top = inside(rect.top + (rect.height - size.height) / 2, size.height, window.innerHeight);
    } else {
      left = inside(rect.left + (rect.width - size.width) / 2, size.width, window.innerWidth);
      const below = rect.bottom + margin;
      top = below + size.height <= window.innerHeight - margin
        ? below : Math.max(margin, rect.top - size.height - margin);
    }
    tooltip.style.left = `${left}px`;
    tooltip.style.top = `${top}px`;
  }

  function schedule(button, delay) {
    hide();
    if (!button) return;
    owner = button;
    timer = window.setTimeout(() => show(button), delay);
  }

  document.addEventListener("pointerover", (event) => {
    const button = target(event);
    if (button && button !== owner) schedule(button, 450);
  });
  document.addEventListener("pointerout", (event) => {
    if (owner && event.target instanceof Node && owner.contains(event.target) &&
        !(event.relatedTarget instanceof Node && owner.contains(event.relatedTarget))) hide();
  });
  document.addEventListener("focusin", (event) => {
    const button = target(event);
    if (button?.matches(":focus-visible")) schedule(button, 100);
  });
  document.addEventListener("focusout", hide);
  document.addEventListener("pointerdown", hide, true);
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape") hide();
  }, true);
  document.addEventListener("scroll", hide, true);
  window.addEventListener("resize", hide);
  window.addEventListener("blur", hide);
  // New tabs and autosaved forms are mounted and retitled asynchronously.
  const observer = new MutationObserver((records) => {
    for (const record of records) {
      if (record.type === "attributes") normalize(record.target);
      else record.addedNodes.forEach(scan);
    }
    if (owner && !owner.isConnected) hide();
  });
  scan(document.body);
  observer.observe(document.body, { childList: true, subtree: true, attributes: true,
    attributeFilter: ["title", attribute, "disabled"] });
})();

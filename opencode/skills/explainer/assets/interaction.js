/* Header switches: dark theme and narrow layout by default. Each choice is
   kept in localStorage when it is available. The label stays fixed and
   aria-pressed reports the state. */
[
  ['[data-theme-toggle]', 'theme', 'light', 'dark', 'explainer-theme'],
  ['[data-width-toggle]', 'width', 'wide', 'narrow', 'explainer-width'],
].forEach(([selector, key, on, off, storageKey]) => {
  const toggle = document.querySelector(selector);
  if (!toggle) return;
  const root = document.documentElement;
  function update() {
    toggle.setAttribute('aria-pressed', String(root.dataset[key] === on));
  }
  toggle.addEventListener('click', () => {
    root.dataset[key] = root.dataset[key] === on ? off : on;
    try {
      localStorage.setItem(storageKey, root.dataset[key]);
    } catch (error) {}
    update();
  });
  toggle.hidden = false;
  update();
});
/* Progressive enhancement: every step is visible if JavaScript is unavailable. */
document.querySelectorAll('.walkthrough').forEach((container) => {
  const controls = container.querySelector('.step-controls');
  const steps = Array.from(container.querySelector('ol').children);
  const previous = controls.querySelector('[data-prev]');
  const next = controls.querySelector('[data-next]');
  const all = controls.querySelector('[data-all]');
  const status = controls.querySelector('[role=status]');
  let current = 0;
  let showAll = false;
  function update() {
    steps.forEach((step, index) => {
      step.hidden = !showAll && index !== current;
    });
    previous.disabled = showAll || current === 0;
    next.disabled = showAll || current === steps.length - 1;
    all.setAttribute('aria-pressed', String(showAll));
    all.textContent = showAll ? 'Show one step' : 'Show all steps';
    status.textContent = showAll
      ? `All ${steps.length} steps`
      : `Step ${current + 1} of ${steps.length}`;
  }
  previous.addEventListener('click', () => {
    current = Math.max(0, current - 1);
    update();
  });
  next.addEventListener('click', () => {
    current = Math.min(steps.length - 1, current + 1);
    update();
  });
  all.addEventListener('click', () => {
    showAll = !showAll;
    update();
  });
  controls.hidden = false;
  update();
});
/* Browsers differ in how closed details print. Open them while printing. */
let closedForPrint = [];
window.addEventListener('beforeprint', () => {
  closedForPrint = Array.from(document.querySelectorAll('details:not([open])'));
  closedForPrint.forEach((detail) => {
    detail.open = true;
  });
});
window.addEventListener('afterprint', () => {
  closedForPrint.forEach((detail) => {
    detail.open = false;
  });
  closedForPrint = [];
});
/* Contents panel. It floats at the edge and opens on hover or keyboard focus
   (CSS), or on a click of its tab (touch screens). Pin keeps it open beside
   the page on wide screens; the choice is kept in localStorage. Without
   JavaScript, hover and focus still open it. */
(() => {
  const toc = document.querySelector('[data-toc]');
  if (!toc) return;
  const root = document.documentElement;
  const tab = toc.querySelector('[data-toc-tab]');
  const pin = toc.querySelector('[data-toc-pin]');
  const links = Array.from(toc.querySelectorAll('a[href^="#"]'));
  const pinned = () => root.dataset.nav === 'pinned';
  function setOpen(open) {
    toc.toggleAttribute('data-open', open);
    tab.setAttribute('aria-expanded', String(open || pinned()));
  }
  function updatePin() {
    pin.setAttribute('aria-pressed', String(pinned()));
    pin.textContent = pinned() ? 'Unpin' : 'Pin';
    pin.setAttribute('aria-label', pinned() ? 'Unpin contents' : 'Pin contents open');
    tab.setAttribute('aria-expanded', String(pinned() || toc.hasAttribute('data-open')));
  }
  tab.addEventListener('click', () => setOpen(!toc.hasAttribute('data-open')));
  pin.addEventListener('click', () => {
    root.dataset.nav = pinned() ? 'floating' : 'pinned';
    try {
      localStorage.setItem('explainer-nav', root.dataset.nav);
    } catch (error) {}
    setOpen(false);
    updatePin();
  });
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape' && toc.contains(document.activeElement) && !pinned()) {
      setOpen(false);
      tab.focus();
    }
  });
  document.addEventListener('pointerdown', (event) => {
    if (!toc.contains(event.target)) setOpen(false);
  });
  links.forEach((link) => {
    link.addEventListener('click', () => {
      if (pinned()) return;
      setOpen(false);
      link.blur();
    });
  });
  pin.hidden = false;
  updatePin();
  /* Mark the section being read. */
  const sections = links
    .map((link) => document.getElementById(link.getAttribute('href').slice(1)))
    .filter(Boolean);
  if (!('IntersectionObserver' in window) || sections.length === 0) return;
  const visible = new Set();
  const observer = new IntersectionObserver(
    (entries) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) visible.add(entry.target);
        else visible.delete(entry.target);
      });
      const current = sections.find((section) => visible.has(section));
      if (!current) return;
      links.forEach((link) => {
        if (link.getAttribute('href') === `#${current.id}`) link.setAttribute('aria-current', 'true');
        else link.removeAttribute('aria-current');
      });
    },
    { rootMargin: '-15% 0px -60% 0px' }
  );
  sections.forEach((section) => observer.observe(section));
})();
/* Sketch labels: keep text at about 12 screen pixels in every panel. A
   label's size is in drawing units, so without this a small drawing shown
   in a wide panel gets large labels. The size is capped so labels cannot
   swamp a drawing squeezed onto a phone. Without JavaScript labels are 11
   drawing units. */
(() => {
  const drawings = Array.from(document.querySelectorAll('.sketch-panel svg'));
  if (drawings.length === 0) return;
  const target = 12;
  function fit(svg) {
    const view = svg.viewBox && svg.viewBox.baseVal;
    const width = svg.getBoundingClientRect().width;
    if (!view || !view.width || !width) return;
    const units = Math.min((target * view.width) / width, 16.5);
    svg.style.setProperty('--sk-font', `${units.toFixed(2)}px`);
  }
  drawings.forEach(fit);
  if ('ResizeObserver' in window) {
    const observer = new ResizeObserver((entries) => entries.forEach((entry) => fit(entry.target)));
    drawings.forEach((svg) => observer.observe(svg));
  }
  window.addEventListener('beforeprint', () => drawings.forEach(fit));
})();

// Runs in every website before its own scripts. Kept tiny on purpose.
(() => {
  if (window.top !== window || window.__lurt) return;
  Object.defineProperty(window, '__lurt', { value: 1 });
  const ipc = window.ipc;
  const send = (m) => { try { ipc.postMessage(JSON.stringify(m)); } catch (_) {} };

  // Browser shortcuts that WebView2 does not handle on its own.
  const KEYS = new Set([
    'ctrl+t', 'ctrl+w', 'ctrl+l', 'ctrl+tab', 'ctrl+shift+tab', 'ctrl+d', 'ctrl+h',
    'ctrl+shift+t', 'ctrl+shift+n', 'ctrl+comma', 'ctrl+j', 'ctrl+shift+b', 'ctrl+shift+o', 'alt+d', 'f6',
    'ctrl+1', 'ctrl+2', 'ctrl+3', 'ctrl+4', 'ctrl+5', 'ctrl+6', 'ctrl+7', 'ctrl+8', 'ctrl+9',
  ]);
  addEventListener('keydown', (e) => {
    let k = e.key.toLowerCase();
    if (k === ',') k = 'comma';
    const c = (e.ctrlKey ? 'ctrl+' : '') + (e.altKey ? 'alt+' : '') + (e.shiftKey ? 'shift+' : '') + k;
    if (KEYS.has(c)) {
      e.preventDefault();
      e.stopImmediatePropagation();
      send({ t: 'key', k: c });
    }
  }, true);

  // Lets the browser close its side panel when you click into the page.
  addEventListener('pointerdown', () => send({ t: 'down' }), { capture: true, passive: true });

  const favicon = () => {
    const l = document.querySelector('link[rel~="icon"], link[rel="apple-touch-icon"]');
    send({ t: 'fav', u: l && l.href ? l.href : location.origin + '/favicon.ico' });
  };
  // The PDF viewer takes no buttons of its own, so ours is drawn over its toolbar,
  // after the page and rotate controls. In a narrow window it sits in the corner.
  const pdfEdit = () => {
    if (document.contentType !== 'application/pdf') return;
    const style = document.createElement('style');
    // The viewer's toolbar ignores page zoom, so every size here is divided by it.
    const px = (n) => `calc(${n}px / var(--z, 1))`;
    style.textContent = `#lurt-edit{position:fixed;z-index:2147483647;top:${px(6)};left:calc(50% + ${px(148)});display:flex;align-items:center;gap:${px(6)};height:${px(28)};padding:0 ${px(13)};border:0;border-radius:${px(6)};background:#8ab4ff;color:#10131a;font:600 ${px(12)} "Segoe UI",sans-serif;cursor:pointer}
      #lurt-edit svg{width:${px(13)};height:${px(13)}}
      #lurt-edit:hover{background:#a8c7ff}
      #lurt-edit.corner{top:auto;left:auto;right:${px(26)};bottom:${px(18)};box-shadow:0 3px 14px #0007}
      @media print{#lurt-edit{display:none}}`;
    const button = document.createElement('button');
    button.id = 'lurt-edit';
    button.title = 'Draw or add text on this PDF';
    button.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20l1-4L16 5l3 3L8 19zM14 7l3 3"/></svg>Edit';
    button.addEventListener('click', () => send({ t: 'editPdf' }));
    document.documentElement.append(style, button);
    let zoom = 1;
    const place = () => button.classList.toggle('corner', innerWidth * zoom < 860);
    addEventListener('resize', place);
    // Lurt says what the page zoom is.
    window.__lurtZoom = (z) => { zoom = z; button.style.setProperty('--z', z); place(); };
    place();
  };
  // The button first: Lurt answers "dom" with the zoom it has to allow for.
  const ready = () => { pdfEdit(); send({ t: 'dom' }); favicon(); };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', ready, { once: true });
  else ready();
})();

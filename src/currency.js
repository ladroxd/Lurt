// Currency converter: writes the price in your currency after each price on the page.
// Lurt supplies the settings and the day's exchange rates; nothing leaves the page.
((cfg) => {
  if (window.__lurtMoney) return;
  const { to, rates } = cfg;
  const tld = location.hostname.split('.').pop();

  const CODES = ('USD EUR GBP JPY CNY CHF CAD AUD NZD SEK NOK DKK PLN CZK HUF RON TRY RUB INR BRL MXN ZAR KRW SGD HKD ' +
    'AED SAR QAR KWD MAD EGP TND DZD NGN ILS THB IDR MYR PHP VND PKR BDT ARS CLP COP PEN UAH').split(' ');
  const SYMBOLS = {
    'US$': 'USD', 'CA$': 'CAD', 'C$': 'CAD', 'AU$': 'AUD', 'A$': 'AUD', 'NZ$': 'NZD', 'HK$': 'HKD', 'NT$': 'TWD', 'S$': 'SGD',
    'MX$': 'MXN', 'R$': 'BRL', '€': 'EUR', '£': 'GBP', '₹': 'INR', '₩': 'KRW', '₽': 'RUB', '₺': 'TRY', '₪': 'ILS',
    '₫': 'VND', '₱': 'PHP', '฿': 'THB', '₴': 'UAH', '₦': 'NGN', 'zł': 'PLN', 'Kč': 'CZK', 'DH': 'MAD', 'Dhs': 'MAD', 'د.م.': 'MAD',
    // The same sign means different money in different countries: go by the site's.
    '$': { ca: 'CAD', au: 'AUD', nz: 'NZD', mx: 'MXN', hk: 'HKD', sg: 'SGD', ar: 'ARS', cl: 'CLP', co: 'COP' }[tld] || 'USD',
    '¥': tld === 'cn' ? 'CNY' : 'JPY',
  };
  const kr = { se: 'SEK', no: 'NOK', dk: 'DKK' }[tld];
  if (kr) SYMBOLS.kr = kr;
  for (const c of CODES) SYMBOLS[c] = c;

  const sym = Object.keys(SYMBOLS).sort((a, b) => b.length - a.length).map((s) => s.replace(/[.$]/g, '\\$&')).join('|');
  const num = "\\d(?:[\\d.,'\\u00a0\\u202f]*\\d)?(?: \\d{3}(?:[.,]\\d{1,2})?)*";
  const mult = '(?:\\s?(k|K|M|bn|B|million|billion)(?![A-Za-z]))?';
  const PRICE = new RegExp(`(?<![A-Za-z$])(${sym})\\s?(${num})${mult}|(?<![\\w.,])(${num})${mult}\\s?(${sym})(?![A-Za-z$\\d])`, 'g');
  const WHOLE = new RegExp(`^\\s*(?:${PRICE.source})\\s*$`);
  const SCALE = { k: 1e3, K: 1e3, M: 1e6, million: 1e6, B: 1e9, bn: 1e9, billion: 1e9 };

  // "1,234.50", "1.234,50", "1 234" and "12,5" all occur: a last group of one or two
  // digits is the cents, every other separator groups thousands.
  const value = (s) => {
    const clean = s.replace(/[\s  ']/g, '');
    const m = clean.match(/^(.*?)[.,](\d{1,2})$/);
    return m ? Number(m[1].replace(/[.,]/g, '') + '.' + m[2]) : Number(clean.replace(/[.,]/g, ''));
  };
  const format = new Intl.NumberFormat('en-US', { style: 'currency', currency: to });
  const convert = (m) => {
    const from = SYMBOLS[m[1] || m[6]];
    const n = value(m[2] || m[4]) * (SCALE[m[3] || m[5]] || 1);
    if (from === to || !rates[from] || !rates[to] || !Number.isFinite(n)) return '';
    return format.format((n / rates[from]) * rates[to]);
  };

  // Tell Lurt how many prices are converted, for the toolbar button.
  const converted = new Map(); // text node or added note -> prices in it, and its text before and after
  let told = '0 0';
  const report = () => {
    let n = 0;
    let found = 0;
    for (const [node, c] of converted) {
      if (node.isConnected) { n += c.count; found += c.found; }
      else converted.delete(node);
    }
    if (`${n} ${found}` !== told) { told = `${n} ${found}`; window.ipc?.postMessage(JSON.stringify({ t: 'money', n, found })); }
  };

  const SKIP = 'script,style,textarea,input,select,code,pre,noscript,svg,[contenteditable]:not([contenteditable="false"]),[data-lurt-money],.a-price';
  const note = (el, text) => {
    const s = document.createElement('span');
    s.dataset.lurtMoney = '';
    s.textContent = ` (≈ ${text})`;
    el.appendChild(s);
    converted.set(s, { count: 1, found: 1 });
  };
  const done = new WeakMap();
  const text = (node) => {
    const el = node.parentElement;
    const was = node.nodeValue;
    if (!el || done.get(node) === was || was.length > 4000 || was.includes('≈') || el.closest(SKIP)) return;
    let count = 0;
    let found = 0;
    const now = was.replace(PRICE, (...m) => { found++; const c = convert(m); if (!c) return m[0]; count++; return `${m[0]} (≈ ${c})`; });
    done.set(node, now);
    if (found) converted.set(node, count ? { count, found, was, now } : { count, found });
    if (count) { node.nodeValue = now; return; }
    // A price split over several elements: "<b>€</b><span>12</span>".
    if (!Object.hasOwn(SYMBOLS, was.trim())) return;
    const box = el.childElementCount ? el : el.parentElement;
    if (!box || box.querySelector('[data-lurt-money]') || box.textContent.length > 24) return;
    const m = box.textContent.match(WHOLE);
    if (!m) return;
    const c = convert(m);
    if (c) note(box, c);
    else converted.set(box, { count: 0, found: 1 });
  };
  const scan = (root) => {
    if (root.nodeType === 3) { text(root); return; }
    if (root.nodeType !== 1) return;
    // Amazon draws prices in pieces and keeps the whole one for screen readers.
    const shops = [...root.querySelectorAll('.a-price')];
    if (root.matches('.a-price')) shops.push(root);
    for (const p of shops) {
      if (p.querySelector('[data-lurt-money]')) continue;
      const m = p.querySelector('.a-offscreen')?.textContent.match(WHOLE);
      if (!m) continue;
      const c = convert(m);
      if (c) note(p, c);
      else converted.set(p, { count: 0, found: 1 });
    }
    const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walk.nextNode()) nodes.push(walk.currentNode);
    nodes.forEach(text);
  };

  // Pages fill in prices as you go.
  let queue = new Set();
  let timer = 0;
  const observer = new MutationObserver((changes) => {
    for (const c of changes) {
      if (c.type === 'characterData') queue.add(c.target);
      else c.addedNodes.forEach((n) => queue.add(n));
    }
    if (!timer) timer = setTimeout(() => { const q = queue; queue = new Set(); timer = 0; q.forEach((n) => n.isConnected && scan(n)); report(); }, 400);
  });
  observer.observe(document.body, { subtree: true, childList: true, characterData: true });
  Object.defineProperty(window, '__lurtMoney', {
    configurable: true,
    value: {
      // Put the page's own prices back.
      off() {
        observer.disconnect();
        clearTimeout(timer);
        for (const [node, { was, now }] of converted) if (now && node.nodeValue === now) node.nodeValue = was;
        converted.clear();
        document.querySelectorAll('[data-lurt-money]').forEach((x) => x.remove());
        delete window.__lurtMoney;
      },
    },
  });
  scan(document.body);
  report();
})(__CFG__);

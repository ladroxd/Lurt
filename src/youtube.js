// YouTube ad blocker. Runs in every frame before the page's own scripts.
// Filter lists can't do this: YouTube serves ads from the same place as videos, so the
// ad schedule is removed from the player's data before the player reads it.
(() => {
  if (!/(^|\.)youtube(-nocookie)?\.com$/.test(location.hostname) || window.__lurtYt) return;
  Object.defineProperty(window, '__lurtYt', { value: 1 });

  const ADS = ['adPlacements', 'adSlots', 'playerAds', 'adBreakHeartbeatParams'];
  const prune = (o) => {
    if (!o || typeof o !== 'object') return o;
    if (Array.isArray(o)) { o.forEach((x) => { if (x && x.playerResponse) prune(x.playerResponse); }); return o; }
    for (const k of ADS) if (k in o) delete o[k];
    if (o.playerResponse) prune(o.playerResponse);
    return o;
  };

  // The first video's data is written into the page; later ones are fetched.
  let initial;
  Object.defineProperty(window, 'ytInitialPlayerResponse', { configurable: true, get: () => initial, set: (v) => { initial = prune(v); } });
  const parse = JSON.parse;
  JSON.parse = function (...args) { return prune(parse.apply(this, args)); };
  const json = Response.prototype.json;
  Response.prototype.json = function () { return json.call(this).then(prune); };

  const css = `ytd-ad-slot-renderer, ytd-rich-item-renderer:has(ytd-ad-slot-renderer), ytd-display-ad-renderer,
    ytd-in-feed-ad-layout-renderer, ytd-promoted-sparkles-web-renderer, ytd-banner-promo-renderer, #masthead-ad,
    #player-ads, ytd-player-legacy-desktop-watch-ads-renderer, .ytp-ad-overlay-container, ytm-promoted-video-renderer,
    ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"] { display: none !important; }`;

  // Anything that still gets through is muted, run to its end and skipped.
  let muted = null;
  const skip = () => {
    const player = document.querySelector('.html5-video-player');
    const video = player && player.querySelector('video');
    if (!video) return;
    if (player.classList.contains('ad-showing')) {
      if (muted === null) muted = video.muted;
      video.muted = true;
      if (Number.isFinite(video.duration) && video.duration > 0) video.currentTime = video.duration;
      document.querySelector('.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern')?.click();
    } else if (muted !== null) {
      video.muted = muted;
      muted = null;
    }
  };

  const start = () => {
    const style = document.createElement('style');
    style.textContent = css;
    document.documentElement.appendChild(style);
    setInterval(skip, 300);
  };
  if (document.documentElement) start();
  else document.addEventListener('DOMContentLoaded', start, { once: true });
})();

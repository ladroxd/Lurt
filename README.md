<p align="center"><img src="assets/lurt.png" width="96" alt="Lurt logo"></p>

<h1 align="center">Lurt</h1>

<p align="center">
  <a href="https://github.com/ladroxd/Lurt/releases/latest/download/LurtSetup.exe"><img src="assets/readme/download.svg" width="300" alt="Download Lurt for Windows"></a>
</p>
<p align="center">
  <img src="assets/readme/version.svg" alt="Version 0.9.4">
  <img src="assets/readme/windows.svg" alt="Windows 10 and 11">
  <img src="assets/readme/size.svg" alt="About 8 MB">
  <img src="assets/readme/rust.svg" alt="Made with Rust">
</p>
<p align="center"><sub>Download <code>LurtSetup.exe</code> and run it: no admin rights needed. <a href="https://github.com/ladroxd/Lurt/releases">All releases</a> · or <code>npm install -g @ladroxd/lurt</code>, then <code>lurt</code></sub></p>

A light, fast browser for Windows, written in Rust, with a liquid-glass interface.

- **Engine:** the WebView2 (Chromium) runtime that ships with Windows, so there is no bundled browser engine. `Lurt.exe` is about 8 MB.
- **Window:** [tao](https://crates.io/crates/tao) + [wry](https://crates.io/crates/wry), borderless with a native blur/acrylic/mica backdrop.
- **Tabs:** one WebView2 per awake tab, all sharing one engine process. New tabs and restored tabs cost nothing until you open them, and idle background tabs go to sleep, sooner when the PC is short of memory.
- **Windows:** drag a tab out of the strip to give it its own window, or onto another window to move it there.
- **Extensions:** a YouTube ad blocker, a currency converter and a page translator (sends the translated text to Google), each switched on or off in Settings.
- **Google on the start page:** Gmail, Images, the apps grid and a switcher for every signed-in account.
- **Updates:** checks GitHub at each start and installs a newer release when you say so.
- **Performance mode:** Settings → Performance switches between Quality (the glass look) and Performance, which turns every effect off and makes pages wait less on the ad blocker, for slower PCs.
- **Private windows:** separate from your normal tabs, grey, signed out, with your bookmarks, favourites and history suggestions hidden.
- **Blocking:** Brave's [adblock-rust](https://crates.io/crates/adblock) engine (EasyList, EasyPrivacy, Peter Lowe's list) on every network request, plus cosmetic filtering and WebView2's built-in tracking prevention.

## Install

`LurtSetup.exe` installs Lurt for your Windows account, adds it to the Start menu and installs the WebView2 runtime if your PC doesn't have it (that step needs internet). Lurt then updates itself.

Releases aren't signed yet, so Windows may show a SmartScreen warning: choose **More info → Run anyway**.

Uninstall it from Windows Settings → Apps. Your settings and history stay on the PC (see [Layout](#layout) for the folders).

## Build from source

```powershell
cargo run --release                 # build and start
target\release\Lurt.exe github.com  # open a page (or search terms) in a new tab
packaging\build.ps1                 # build dist\LurtSetup.exe (needs Inno Setup 6)
```

## Startup

The window appears in about 30 ms with a shimmering skeleton of the UI, drawn natively while the WebView2 engine starts underneath (0.3 s warm, a few seconds on the first launch after boot), then fades into the real interface. New tabs show a page skeleton instead of a white flash until the site has content.

The PDF editor uses [PDF.js](https://github.com/mozilla/pdf.js) and [pdf-lib](https://github.com/Hopding/pdf-lib); their licenses are in `assets/pdfedit/LICENSES.txt`.

`LURT_BENCH=1` prints startup timings to stderr without showing a window. `LURT_DATA=<dir>` uses a separate profile.

## Your data

Settings → Your data imports bookmarks and history:

- from Chrome, Edge, Brave, Vivaldi and Opera profiles on this PC (one profile, or all of them at once);
- from Google Takeout (`BrowserHistory.json`, `Bookmarks.html`) or any bookmarks `.html` export.

Passwords and signed-in sessions can't be imported, because Chromium encrypts them for the browser that saved them. Lurt saves passwords and autofill data itself once you sign in.

## Shortcuts

| Keys | Action |
| --- | --- |
| Ctrl+T / Ctrl+W | New / close tab |
| Ctrl+Shift+T | Reopen closed tab |
| Ctrl+Scroll, Ctrl+ +/-, Ctrl+0 | Zoom in or out, reset |
| Ctrl+Tab, Ctrl+1…9 | Switch tabs |
| Ctrl+L, Alt+D, F6 | Address bar (Alt+Enter opens in a new tab) |
| Ctrl+D | Bookmark page |
| Ctrl+H / Ctrl+Shift+O / Ctrl+, | History / All bookmarks / Settings |
| Ctrl+Shift+B | Show or hide the bookmarks bar |
| F5, Alt+←/→ | Reload, back/forward |

## Mods

`%APPDATA%\Lurt\mods` (Settings → Mods → Open mods folder):

- `ui\*.css`: restyle the browser. Every visual property is a CSS variable (`--r`, `--accent`, `--tint`, `--g1`, `--g2`, …) in `ui/style.css`.
- `sites\all.css`, `sites\all.js`: apply to every website.
- `sites\<domain>.css` / `.js`: apply to one site and its subdomains, e.g. `youtube.com.css`.

## Layout

```
src/main.rs     window, event loop, tab management, UI <-> Rust messages
src/tabs.rs     page views + WebView2 hooks (blocking, fullscreen, history, snapshots)
src/blocker.rs  filter list download / cache / engine
src/splash.rs   native startup skeleton (per-pixel-alpha window, software-rendered)
src/importer.rs bookmarks/history import from other browsers and Google Takeout
src/update.rs   checks GitHub releases at start, installs and restarts
src/runtime.rs  checks for the WebView2 runtime at start
src/store.rs    settings.json, SQLite history + bookmarks, session, mods
src/glass.rs    window backdrop, rounded page corners
src/content.js  tiny script injected into websites (shortcuts, favicon, DOM-ready)
ui/             the browser interface (HTML/CSS/JS, compiled into the exe)
packaging/      release build, installer, npm and Microsoft Store packages
```

Data lives in `%APPDATA%\Lurt` (settings, history, mods) and `%LOCALAPPDATA%\Lurt\WebView` (cookies, cache).

## Code signing policy

Releases are not signed yet. See the [code signing policy](CODE_SIGNING.md).

## Privacy and license

Lurt collects nothing: see the [privacy policy](PRIVACY.md). Released under the [MIT License](LICENSE).

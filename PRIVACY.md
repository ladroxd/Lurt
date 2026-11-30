# Privacy

Lurt has no servers, accounts, analytics or telemetry. Its developer receives nothing from your copy.

## What stays on your PC

History, bookmarks, settings, open tabs and the downloads list are stored in your Windows user profile (`%APPDATA%\Lurt`). Cookies, cache, saved passwords and form data are kept by the WebView2 engine in `%LOCALAPPDATA%\Lurt`. **Settings → Account** shows what is saved and can delete all of it.

Editing a PDF from a website downloads it once more, without your cookies. The editor works on your PC and uploads nothing.

If you choose **Make default**, Lurt adds itself to your user account's Windows registry so Windows can list it as a browser. **Settings → Browsing** removes it again.

Importing from another browser reads that browser's bookmarks and history on your PC, only when you ask. Passwords and cookies are not imported.

## What Lurt connects to

- **Websites you open**, and your chosen search engine when you search.
- **Filter list hosts** (easylist.to, pgl.yoyo.org, ublockorigin.github.io, secure.fanboy.co.nz, raw.githubusercontent.com), to download the ad and tracker lists you have turned on. Lists are refreshed every few days.
- **Site icons:** Lurt may request a site's icon or home page to show it on the start page, bookmarks and loading screen.
- **Google, if you sign in to Google in Lurt:** Lurt asks `accounts.google.com`, with your Google cookies, which accounts are signed in, to show your name and photo. Nothing is sent anywhere else.
- **GitHub** (`api.github.com`, `github.com`): at each start Lurt asks for the latest release, and downloads it if you choose to update. Nothing about you is sent.
- **Secure DNS**, only if you turn it on: lookups go to the provider you pick.
- **Google Translate** (`translate.googleapis.com`), only if you turn the translator on: the text of a page you translate is sent there. With "Translate automatically" on, that happens for every page in another language, except in private tabs, where you press the button.
- **Exchange rates** (`open.er-api.com`), only if you turn the currency converter on: Lurt downloads the day's rates. Nothing about you or the page is sent.

## The engine

Pages are shown by Microsoft's WebView2 runtime, which is part of Windows and is covered by the [Microsoft privacy statement](https://privacy.microsoft.com/privacystatement).

## Questions

Open an issue at <https://github.com/ladroxd/Lurt/issues>.

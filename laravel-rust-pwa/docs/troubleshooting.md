---
title: "Troubleshooting"
description: "Fix a PWA that doesn't install or work offline: HTTPS, the install prompt, the service worker scope, old caches after a deploy, iPhone and iPad limits and boot errors."
head:
    - - meta
      - name: robots
        content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1'
    - - meta
      - name: googlebot
        content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1'
    - - meta
      - name: bingbot
        content: 'index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1'
---
<div style="display:none" hidden aria-hidden="true" data-nosnippet>
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/troubleshooting.md
</div>

# Troubleshooting

Most problems with an installable app come from the browser, not the server: a page that isn't secure, a service worker that hasn't taken over yet, or a cached copy. Start with `APP_DEBUG=true`, the browser console and Chrome's DevTools, **Application** tab.

## Seeing what the script does

With `APP_DEBUG=true`, the page script logs each step to the browser console, each line starting with `[pwa]`:

```text
[pwa] Service worker registered: https://example.com/
```

When the service worker can't register, the console says why:

| Message | Cause |
| --- | --- |
| `Service workers are not supported.` | The browser has no service workers, or they're turned off, such as in some private windows |
| `Service workers need HTTPS, or localhost during development.` | The page isn't a secure context. See [HTTPS and secure contexts](#https-and-secure-contexts) |
| `Service worker registration failed:` and the browser's error | `/sw.js` didn't load or install. Open `/sw.js` in the browser and check **Application → Service workers** |

No `[pwa]` lines at all means the script isn't on the page: check that the root view prints [`pwa_scripts()`](pwa-scripts.md#where-it-goes), or that `APP_DEBUG` is `true`.

## HTTPS and secure contexts

Browsers run service workers, and offer to install apps, only on secure pages:

- `https://` pages,
- `http://localhost` and `http://127.0.0.1`, during development.

Any other `http://` address isn't secure, such as `http://192.168.1.20:8000` on your network or `http://myapp.test`. There, the script doesn't register the service worker, and the browser doesn't offer to install the app. The pages still work as a normal website.

- **In production,** serve the application over HTTPS.
- **On a phone during development,** connect an Android phone by USB and forward the port in `chrome://inspect`, so the phone opens the app at `localhost`. Or put the app behind an HTTPS tunnel or a local certificate.
- **Behind a proxy that ends HTTPS,** the browser sees `https://`, which is what counts. The page is secure even when the application itself listens on HTTP.

## The install prompt doesn't show

The **Install app** button appears only when the browser fires `beforeinstallprompt`. Check, in order:

1. **The browser.** Chrome, Edge and other Chromium browsers fire it. Firefox, and Safari on a Mac, don't, so their users install from the browser's menu where it offers one. Safari on iPhone and iPad shows the [Add to Home Screen hint](install-button.md#on-iphone-and-ipad) instead.
2. **The page is secure.** See [HTTPS and secure contexts](#https-and-secure-contexts).
3. **The manifest is installable.** Open **Application → Manifest** in DevTools: its **Installability** section lists what's missing. The package's [boot checks](configuration.md#checks-at-boot) already require the 192x192 and 512x512 icons.
4. **The app isn't installed already.** An installed app gets no prompt. Uninstall it, or use a new browser profile.
5. **The button wasn't dismissed.** Its **×** hides it in that tab. Open the page in a new tab.
6. **The button is on.** `PWA_INSTALL_BUTTON=false` leaves it out.
7. **You've used the page.** Chrome waits until the user has interacted with the site, such as with a click, before it fires the event.

`PWA_DISPLAY=browser` asks browsers to open the app in a normal tab, so they may not offer it as an app. Keep the default, `standalone`, unless you mean that.

## A page isn't controlled by the service worker

**Application → Service workers** in DevTools shows the service worker's scope, and the page's **Network** tab shows `(ServiceWorker)` beside the requests it answers. A page isn't controlled when:

- **It's outside the scope.** With `PWA_SCOPE=/app/`, `/` and `/about` aren't controlled: they don't load offline, and they open in the browser, not in the installed app. Widen the scope, or move the pages under it. See [Scope](service-worker.md#scope).
- **It's the first visit.** The service worker installs in the background. It controls the open pages once it activates, and every page loaded after that.
- **The page bypasses it.** A hard reload, such as Shift and Reload, and DevTools' **Bypass for network** option skip the service worker.
- **The page doesn't print `pwa_scripts()`.** Pages without it don't register the service worker, but they're still controlled once another page has registered it.

The service worker is always served from `/sw.js`, at the site root, so any scope on the site works.

## Old files after a deploy

After a deploy, users see the old version until the new service worker takes over:

- **The new version waits.** It takes over when the user clicks **Reload** in the update bar, or once every tab of the app is closed. That keeps a page from running with files from two versions. See [Updates](service-worker.md#updates).
- **The new version didn't install.** Every precached path must load. A `PWA_PRECACHE` path that now returns `404` or redirects to a login page stops the install, and the old version keeps running. **Application → Service workers** shows the error.
- **A file kept its name.** The cache version follows the package's version, the manifest and the precached paths, not the content of your files. After changing an icon, the offline page or a precached file without a hash in its name, set a new [cache version](service-worker.md#cache-versions):

```ini [.env]
PWA_CACHE_VERSION=2026-12-04
```

- **`/sw.js` is cached by a CDN or a proxy.** The package sends `cache-control: no-cache` so browsers check for a new version on every visit. Make sure nothing between the application and the browser caches `/sw.js` for longer.

To start over in your own browser, open **Application → Storage** in DevTools and click **Clear site data**.

## Limits on iPhone and iPad

Safari on iOS and iPadOS installs web apps differently:

- **No install prompt.** Users install from **Share → Add to Home Screen**. The package shows a hint that says so, in Safari only, until the app runs from the Home Screen.
- **The Home Screen icon** comes from the `apple-touch-icon` link, which the package prints: the 180x180 icon when you have one, otherwise the first icon shown as it is. See [Where the icons are used](manifest-and-icons.md#where-the-icons-are-used).
- **The status bar** follows `apple-mobile-web-app-status-bar-style`, which the package sets to `default`.
- **Stored data can be cleared.** Safari can delete a website's storage, its service worker caches included, when the site isn't used for a while. An app on the Home Screen keeps its own storage, apart from Safari's.

The service worker, the offline page and the update bar work the same as in other browsers.

## The application doesn't start

The provider checks the settings when the application boots, and stops it with an error that names the setting to fix. The three errors are listed in [Checks at boot](configuration.md#checks-at-boot):

```text
booting `erag_pwa::provider::PwaServiceProvider` failed: the start URL `/home` isn't within the scope `/app/`, so browsers ignore the scope. Change `PWA_START_URL` or `PWA_SCOPE`
```

A keyword setting with a value it doesn't know stops the application too, with the valid values:

```text
the environment is invalid:
  - `PWA_DISPLAY` is set to `window`, which is invalid: expected `fullscreen`, `standalone`, `minimal-ui` or `browser`
```

## The manifest doesn't change

- **A `public/manifest.json` file exists.** `/manifest.json` serves that file instead of your settings. Run `laravel erag:update-manifest` again, or delete the file. See [Which manifest is served](updating-the-manifest.md#which-manifest-is-served).
- **The app is installed.** Browsers check an installed app's manifest for changes on their own schedule, usually when the app opens, and may ask the user before they change its name or icon.
- **Check what's served.** Open `/manifest.json`, or **Application → Manifest** in DevTools.

## The offline page doesn't show

- **The service worker isn't active yet.** Wait until **Application → Service workers** shows it activated, then go offline.
- **The page is precached.** Precached pages open from the cache instead of the offline page. That's intended.
- **The page is outside the scope.** The service worker doesn't see its requests.
- **A changed offline view doesn't show.** Browsers keep the cached copy until the cache version changes. Set a new `PWA_CACHE_VERSION`. See [After changing it](offline-page.md#after-changing-it).

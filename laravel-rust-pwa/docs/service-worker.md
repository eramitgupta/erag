---
title: "Service worker and caching"
description: "How /sw.js caches: precached core files, network-first pages with the offline page as the fallback, cache-first static files, versioned caches and the update flow."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/service-worker.md
</div>

# Service worker and caching

A service worker is a script that the browser runs beside your pages. It sees every request they make, so it can answer from a cache when the network is slow or gone. The package generates one from your settings and serves it at `/sw.js`, with `cache-control: no-cache`, so browsers check for a new version on every visit.

## How requests are handled

| Requests | Strategy |
| --- | --- |
| Install | Precaches the offline page, the manifest, the icons on this site and the `PWA_PRECACHE` paths, bypassing the HTTP cache. Every path must load, or the new version doesn't install |
| Pages | Network first, with navigation preload. When the network fails: the stored copy of a precached page, such as `/`, otherwise the offline page. Only precached pages are stored, so private pages never stay on the device |
| Styles, scripts, images, fonts and the manifest | Cache first, then the network, keeping a copy of each successful response. The runtime cache keeps its newest 200 entries. Offline, a file that isn't cached fails as it would without the service worker |
| Other requests, other sites and anything but `GET` | Not handled by the service worker: they go to the network as usual |
| Activate | Deletes this package's caches from earlier versions, then controls the open pages |

Requests your pages make with `fetch`, such as JSON from an API, aren't cached, so they always get fresh data.

## Precaching core files

The service worker always precaches the offline page, the manifest and the icons. List other paths in `PWA_PRECACHE` to have them available offline from the first visit:

```ini [.env]
PWA_PRECACHE=/, /css/app.css, /js/app.js
```

The service worker's list then reads:

```js [/sw.js]
const PRECACHE_URLS = ["/offline.html", "/manifest.json", "/vendor/pwa/icon-192x192.png", "/vendor/pwa/icon-512x512.png", "/vendor/pwa/icon-maskable-512x512.png", "/", "/css/app.css", "/js/app.js"];
```

A precached page, such as `/`, is stored when the service worker installs and refreshed each time it loads from the network. Offline, it opens from the cache instead of the offline page.

Precache only public pages and files:

- **Every path must load.** One `404` and the new version doesn't install; the previous version keeps running.
- **Paths only.** A path on another site stops the application at boot: see [Configuration](configuration.md#checks-at-boot).
- **Public pages only.** A precached page is stored on the device and shown offline to whoever opens the app there. Don't precache pages with private data.
- **Files with a hash in their name,** such as the files Vite builds, don't need precaching. The first page that uses them stores them in the runtime cache.

## Cache versions

The caches are named after a version:

```js [/sw.js]
const CACHE_PREFIX = "erag-pwa-";
const CACHE_VERSION = "v1-03d00b8733d28e68";
const PRECACHE = `${CACHE_PREFIX}precache-${CACHE_VERSION}`;
const RUNTIME = `${CACHE_PREFIX}runtime-${CACHE_VERSION}`;
```

The version is `PWA_CACHE_VERSION`, `v1` by default, followed by a hash of the package's version, the manifest and the precached paths. When any of them changes, `/sw.js` changes, the browser installs the new version, and the new version deletes the old caches when it takes over.

Files that keep their name when their content changes aren't part of the hash. After changing one, set a new cache version so browsers fetch it again:

- an icon file, such as `public/vendor/pwa/icon-192x192.png`,
- the [offline page](offline-page.md#overriding-the-page) view,
- a precached file without a hash in its name, such as `/css/app.css`,
- a `public/manifest.json` that differs from the settings.

```ini [.env]
PWA_CACHE_VERSION=2026-12-04
```

Any text works. A date or a release number makes it easy to see which version a browser runs: open DevTools, **Application → Cache storage**.

## Updates

A new version of the service worker doesn't take over open pages by itself, so a page never runs with files from two versions. Once it's installed and waiting:

1. the page fires a `pwa:update-ready` event on `window`,
2. the update bar says "A new version is available." with a Reload button,
3. Reload activates the new version and reloads the page.

Pages that stay open look for a new version every hour.

### Your own update prompt

Set `PWA_UPDATE_PROMPT=false` to leave the update bar out, and listen for the event. Its `detail.update()` activates the new version and reloads the page:

```js
window.addEventListener("pwa:update-ready", (event) => {
    if (confirm("A new version is available. Reload now?")) {
        event.detail.update();
    }
});
```

`event.detail.registration` is the service worker's registration. The event fires whether the update bar is on or off.

## Scope

The service worker is served from the site root, so it can control every page. It registers for the configured scope, `/` by default. To make only part of the site an app, narrow the scope and start the app inside it:

```ini [.env]
PWA_SCOPE=/app/
PWA_START_URL=/app/
```

Pages outside the scope aren't controlled: they don't load offline, and they open in the browser, not in the installed app. A start URL outside the scope stops the application at boot.

## Common mistakes

- **A path in `PWA_PRECACHE` that doesn't load,** such as a page that redirects to the login page or a file that was renamed. The new version never installs. Check **Application → Service workers** in DevTools for the error.
- **Expecting a deploy to show at once.** The new version waits until the user clicks Reload, or until every tab of the app is closed.
- **Changing an icon or the offline page without a new `PWA_CACHE_VERSION`.** Browsers keep serving the cached copy.
- **Precaching pages with private data,** such as an account page. The cached copy stays on the device after the user signs out.

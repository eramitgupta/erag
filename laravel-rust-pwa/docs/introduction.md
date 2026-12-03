---
title: "Introduction"
description: "Laravel PWA for Rust makes a Laravel for Rust application an installable Progressive Web App: a manifest, a service worker, an offline page and an install button."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/introduction.md
</div>

# Introduction

A Progressive Web App is a website that browsers can install like a native app. It gets an icon on the home screen or in the dock, opens in a window of its own, and keeps working when the connection drops. Three things make that possible: a **web app manifest** that describes the app, a **service worker** that caches files and answers requests when the network is gone, and **HTTPS**.

Laravel PWA for Rust gives a Laravel for Rust application the first two, built from one set of settings. You register one service provider and add one line to your root view. The library is imported as `erag_pwa`, and it needs nothing beyond `laravel-rust` and the Rust standard library.

## What the package adds

| What | Where | Guide |
| --- | --- | --- |
| The web app manifest | `GET /manifest.json` | [Manifest and icons](manifest-and-icons.md) |
| The service worker | `GET /sw.js` | [Service worker and caching](service-worker.md) |
| The offline page | `GET /offline.html` | [Offline page](offline-page.md) |
| Default icons in Rust orange | `/vendor/pwa/icon-192x192.png`, `icon-512x512.png` and `icon-maskable-512x512.png` | [Manifest and icons](manifest-and-icons.md#the-default-icons) |
| `theme-color`, the Apple web app tags, favicons and the manifest link | Every page's `<head>` | [Head tags](head-tags.md) |
| The install button, the update bar and the service worker registration | `{{ pwa_scripts() }}` in your root view | [The pwa_scripts() line](pwa-scripts.md) |
| A command that writes `public/manifest.json` | `laravel erag:update-manifest` | [Updating the manifest](updating-the-manifest.md) |
| Checks of the settings | When the application starts | [Configuration](configuration.md#checks-at-boot) |

The routes are registered at the site root, outside any middleware group, so the service worker can control every page of the application.

## How it fits together

1. Every page's `<head>` links the manifest, `/manifest.json`, and the icons.
2. `{{ pwa_scripts() }}`, at the end of `<body>`, registers `/sw.js` once the page has loaded. It does this only in a secure context: over HTTPS, or on `localhost` during development.
3. The service worker installs. It caches the offline page, the manifest, the icons and any paths you list in `PWA_PRECACHE`.
4. The browser sees a valid manifest and a service worker, and offers to install the app. The package's install button appears. Safari on iPhone and iPad, which has no install prompt, gets a short "Add to Home Screen" hint instead.
5. When the network fails, pages come from the cache when they were precached, and otherwise the offline page appears. It reloads by itself once the connection is back.
6. After a deploy that changes the service worker, the new version waits. The page shows a "new version" bar, and Reload switches to it.

## Next steps

- [Install the package](installation.md) and register the service provider.
- [Configure](configuration.md) the app's name, colors and display mode.
- [Add your own icons](manifest-and-icons.md#setting-your-own-icons), screenshots and shortcuts.
- Read [how the service worker caches](service-worker.md) before you list files in `PWA_PRECACHE`.

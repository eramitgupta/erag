---
title: "Offline page"
description: "The page the service worker shows when a page can't load, what it shows, and how to replace it with a view of your own."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/offline-page.md
</div>

# Offline page

When a page can't load and the service worker has no stored copy of it, the service worker shows the offline page instead of the browser's error. It's served at `/offline.html` from the `pwa::offline` view, and the service worker caches it when it installs, so it's always there.

## What it shows

- A connecting loader: a laptop sends a packet to a server and back.
- "You're offline", a short message and a **Try again** button.
- Signal rings that ping out over a grid in the app's theme color. The grid fades out behind the text, so it stays easy to read.
- The app's name at the bottom, and the app's icon in the browser tab.

When the connection comes back, the page turns green, says "Back online" and reloads by itself. The rings draw on a canvas and the loader is inline SVG, so the page needs nothing from the network. Both stay still for users who prefer reduced motion. A theme color too light to show on white falls back to Rust orange.

The page's `<title>` is `You're offline · ` followed by the app's name.

## Seeing it

Open `/offline.html` in the browser to see the page while you're online. To see it as users do, open DevTools, check **Network → Offline**, and go to a page that isn't precached.

## Overriding the page

Create `resources/views/vendor/pwa/offline.html` in your application. It replaces the package's view; no code or setting is needed. It's a view like any other, with these variables:

| Variable | Value |
| --- | --- |
| `name` | The app's `name`, from `PWA_NAME` or `APP_NAME` |
| `theme_color` | The app's `theme_color`, such as `#ce422b` |
| `icon` | The URL of the first icon shown as it is, which the service worker caches |

The simplest page needs no variables:

```html [resources/views/vendor/pwa/offline.html]
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <title>You're offline</title>
</head>
<body>
    <h1>You're offline</h1>
    <p>Check your internet connection, then try again.</p>
</body>
</html>
```

A fuller page uses the app's name, color and icon, reloads when the connection is back, and works with a Content Security Policy:

```html [resources/views/vendor/pwa/offline.html]
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    <meta name="theme-color" content="{{ theme_color }}">
    <title>You're offline · {{ name }}</title>
    {% if icon %}<link rel="icon" href="{{ icon }}">{% endif %}
    <style{% if csp_nonce() %} nonce="{{ csp_nonce() }}"{% endif %}>
        body {
            display: grid;
            place-items: center;
            min-height: 100vh;
            margin: 0;
            font-family: system-ui, sans-serif;
            text-align: center;
        }

        button {
            padding: 10px 18px;
            border: 0;
            border-radius: 8px;
            color: #fff;
            background: {{ theme_color }};
            font: inherit;
        }
    </style>
</head>
<body>
    <main>
        {% if icon %}<img src="{{ icon }}" alt="" width="96" height="96">{% endif %}
        <h1>You're offline</h1>
        <p>{{ name }} is back as soon as your connection is.</p>
        <button type="button" data-retry>Try again</button>
    </main>
    <script{% if csp_nonce() %} nonce="{{ csp_nonce() }}"{% endif %}>
        const reload = () => window.location.reload();
        document.querySelector("[data-retry]").addEventListener("click", reload);
        window.addEventListener("online", reload);
    </script>
</body>
</html>
```

### Rules for your page

- **Keep it self-contained.** Users see it when the network is down, so keep its styles, scripts and images inline. A stylesheet, a font or a `vite()` line that loads from the network may not load at all.
- **Use the `icon` variable for images.** The service worker caches the icons, so the icon URL loads offline.
- **Print the CSP nonce** in the `nonce` attribute of each inline `<style>` and `<script>`, as above, when the application uses a Content Security Policy. Use a click listener rather than an `onclick` attribute, which a strict policy blocks.
- **Leave out `{{ pwa_scripts() }}`.** The offline page doesn't need the install button or the registration.

### After changing it

Browsers keep the offline page they cached until the service worker's cache version changes, and the view's content isn't part of that version. After changing the view, set a new cache version:

```ini [.env]
PWA_CACHE_VERSION=v2
```

See [Cache versions](service-worker.md#cache-versions).

## Common mistakes

- **Testing offline right after the first visit.** The service worker installs in the background. Wait until **Application → Service workers** shows it activated, then go offline.
- **A changed view that doesn't show.** Browsers serve the cached copy. Set a new `PWA_CACHE_VERSION`, then reload once online.
- **A layout with external files.** A view that extends your site's layout pulls in stylesheets and scripts from the network, which fail offline. Write the page on its own.
- **The view in the wrong folder.** The path is `resources/views/vendor/pwa/offline.html`, with `vendor/pwa/` in it.

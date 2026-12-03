---
title: "The pwa_scripts() line"
description: "Where {{ pwa_scripts() }} goes in the root view, in a plain and an Inertia application, what it prints, and how it works with a Content Security Policy."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/pwa-scripts.md
</div>

# The pwa_scripts() line

`{{ pwa_scripts() }}` is the one line the package needs in your views. It prints the install button, the update bar and the script that registers the service worker. The service provider adds the template function, so there's nothing to import.

## Where it goes

Put it right before `</body>`, after your page's content. It prints elements that belong in `<body>`, and its script registers the service worker once the page has loaded.

### In a plain application

```html [resources/views/home.html]
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    {{ head() }}
</head>
<body>
    <main>Home</main>

    {{ pwa_scripts() }}
</body>
</html>
```

### In an Inertia application

An Inertia application has one root view, which every page renders into. Keep your existing tags, such as the `vite()` line, and put the line after `{{ inertia }}`, the element your pages render into, not inside a page component:

```html [resources/views/app.html]
<!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        {{ inertia_head }}
    </head>
    <body>
        {{ inertia }}

        {{ pwa_scripts() }}
    </body>
</html>
```

Inertia loads later pages without reloading the root view, so the install button, the update bar and the registration are printed once and stay for the whole visit.

## What it prints

In this order:

1. A `<style>` with the install button's and the update bar's styles. It's left out when both are turned off.
2. The install button, `<div id="pwa-install">`, hidden until the browser offers to install the app. Left out with `PWA_INSTALL_BUTTON=false`.
3. The update bar, `<div id="pwa-update">`, hidden until a new version is ready. Left out with `PWA_UPDATE_PROMPT=false`.
4. A `<script>` that registers `/sw.js` for the configured scope, runs the install button and fires the update event.

The markup, without any settings:

```html
<div id="pwa-install" class="pwa-install" data-mode="install" hidden>
    <button type="button" class="pwa-install__button" data-pwa-install hidden><img src="/vendor/pwa/icon-192x192.png" alt="">Install app</button>
    <p class="pwa-install__hint" data-pwa-ios hidden>To install this app, tap Share, then Add to Home Screen.</p>
    <button type="button" class="pwa-dismiss" data-pwa-dismiss aria-label="Dismiss">&times;</button>
</div>
<div id="pwa-update" class="pwa-update" role="status" hidden>
    <span>A new version is available.</span>
    <button type="button" class="pwa-update__reload" data-pwa-reload>Reload</button>
    <button type="button" class="pwa-dismiss" data-pwa-dismiss aria-label="Dismiss">&times;</button>
</div>
```

The script starts with its options, filled in from the settings:

```js
const options = {
    "serviceWorker": "/sw.js",
    "scope": "/",
    "debug": false
};
```

The script registers the service worker only when the browser supports service workers and the page is in a secure context: over HTTPS, or on `localhost`. Pages that stay open look for a new version of the service worker every hour.

## Outside a template

`erag_pwa::scripts()` returns the same HTML as a `String`, for pages you build without the template function:

```rust
let html = erag_pwa::scripts();
```

It reads the running application's settings, so call it while handling a request. It panics outside the application.

## Content Security Policy

When the request has a CSP nonce, the `<style>` and `<script>` tags carry it, so a strict `Content-Security-Policy` doesn't block them:

```html
<style nonce="r4nd0m">
<script nonce="r4nd0m">
```

The nonce is the one the framework's `csp_nonce()` returns for the request. Without one, the tags have no `nonce` attribute.

## Logging to the console

With `APP_DEBUG=true`, the script logs what it does to the browser console, each line starting with `[pwa]`:

```text
[pwa] Service worker registered: https://example.com/
[pwa] A new version is ready.
[pwa] Install prompt: accepted
[pwa] The app was installed.
```

When the service worker can't register, it says why: `Service workers are not supported.`, `Service workers need HTTPS, or localhost during development.`, or `Service worker registration failed:` with the browser's error. With `APP_DEBUG=false`, the script logs nothing.

## Common mistakes

- **The line in `<head>`.** Its `<div>` and `<button>` elements belong in `<body>`. Put it right before `</body>`.
- **The line in a page or a layout used by some pages only.** Pages without it don't register the service worker or show the install button. Put it in the root view that every page uses.
- **The line printed twice,** for example in the root view and in a layout. The page then has two install buttons with the same `id`. Print it once.
- **Expecting the install button or the registration on plain HTTP.** Over HTTP on any host other than `localhost`, the browser doesn't allow service workers, so nothing registers. With `APP_DEBUG=true`, the console says so.

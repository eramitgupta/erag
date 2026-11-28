---
title: "Introduction and Capabilities"
description: "Learn how erag/laravel-pwa transforms your Laravel application into a fast, installable, and offline-capable Progressive Web App."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/introduction.md
</div>

# Introduction

`erag/laravel-pwa` adds the basic pieces of a Progressive Web App to a Laravel project. It publishes a web manifest, a small service worker, an offline page and a default logo into your `public/` folder, and gives you two Blade directives that link them into your layout. Settings live in `config/pwa.php`, so you change the app name, colors and icon in PHP instead of editing JSON by hand.

## What is a PWA?

A Progressive Web App is a website that the browser can install like an app. Once installed, it opens in its own window, gets an icon on the home screen or desktop, and can show a fallback page when the network is down. Browsers only allow this on a secure origin (HTTPS, or `localhost` during development), and they need two things from your site: a manifest file that describes the app, and a registered service worker.

## When to use this package

Use it when you have a Laravel app rendered from a Blade layout (plain Blade, Livewire, or an Inertia root view for Vue or React) and you want it to be installable with an offline fallback page, without setting up a build plugin. It is a good fit for admin panels, dashboards and internal tools where "add to home screen" and a friendly offline screen are enough.

It is not a full offline caching layer. The bundled `public/sw.js` only stores `offline.html`. Pages, CSS and JavaScript still come from the network. If you need assets cached for offline use, edit the published `public/sw.js` yourself.

## What you get

| Piece | Where it lives | What it does |
| ----- | -------------- | ------------ |
| Config | `config/pwa.php` | Manifest values, install button, debug logging, Livewire option |
| Manifest | `public/manifest.json` | Written by `php artisan erag:update-manifest` or the [PWA facade](./facade.html) |
| Service worker | `public/sw.js` | Serves `offline.html` when a page load fails |
| Offline page | `public/offline.html` | A self-contained page with inline CSS |
| Logo | `public/logo.png` | The default icon, 512x512 |
| Blade directives | `@PwaHead`, `@RegisterServiceWorkerScript` | Print the meta tags, manifest link, install button and registration script |

## A complete setup in four steps

```bash
composer require erag/laravel-pwa
php artisan erag:install-pwa
php artisan erag:update-manifest
```

```blade
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    @PwaHead
    <title>My App</title>
</head>
<body>
    <main>...</main>

    @RegisterServiceWorkerScript
</body>
</html>
```

Open the site over HTTPS. In Chrome's DevTools, the Application tab now lists the manifest and a service worker for `sw.js`. On browsers that support it, a round install button with your logo appears in the bottom-right corner.

The package works with Laravel 8 to 13 and PHP 8.0 or newer, as declared in its `composer.json`.

## Common mistakes

- **Testing over plain HTTP on a phone or a LAN IP.** Only HTTPS and `localhost` count as secure, so the service worker does not register and no install prompt shows.
- **Skipping `erag:update-manifest` after install.** The published `manifest.json` uses black (`#000000`) colors, while the config uses `#6777ef`. Run the command so the file matches your config.
- **Expecting cached pages offline.** Only the offline page is cached. See [Install Prompt and Offline Support](./install-prompt.html).

Found a bug or want to suggest a feature? Read the [contributing guide](./contributing.html).

## Next steps

- [Installation](./installation.html) for the full install steps and published files.
- [Configuration](./configuration.html) for every option in `config/pwa.php`.
- [Blade Directives](./directives.html) for the exact HTML each directive prints.

---

## Secure Connection Warning ⚠️

> [!WARNING]
> Progressive Web Apps **require a secure HTTPS connection** to operate. If your local dev environment or production site runs on plain HTTP, the service worker will not register, and PWA prompts will not show up.

---

## Screenshots and Interface Previews 📸

### PWA Configuration Dashboard
An example admin screen where the manifest values and logo are changed from a form, using the [PWA facade](./facade.html) and the [logo upload helper](./logo-upload.html):

![PWA settings dashboard](https://github.com/user-attachments/assets/27c08862-0557-4fbd-bd8f-90b9d05f67b3)

### Custom Offline Page
When a full page load fails because the device is offline, the service worker shows the published `offline.html` instead of the browser's connection error:

![Offline page fallback](https://github.com/user-attachments/assets/1a80465e-0307-43ac-a1bc-9bca2cf16f8d)

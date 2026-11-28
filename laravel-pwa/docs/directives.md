---
title: "Blade Directives and Service Worker"
description: "Add @PwaHead and @RegisterServiceWorkerScript to a Laravel Blade layout to print PWA meta tags, the manifest link and service worker registration."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/directives.md
</div>

# Blade Directives

The package connects to your pages through two Blade directives. Add them once, in the layout that every page uses, and every page gets the manifest link, the meta tags, the install button and the service worker. You don't need any JavaScript build step for this. Both directives read `config/pwa.php` on each request, described in [Configuration](./configuration.html).

## 1. `@PwaHead`

Place the `@PwaHead` directive inside the `<head>` block of your main HTML layout file. It prints the theme color, the Apple and mobile web app meta tags, the touch icon, and the `<link rel="manifest">` tag.

```blade
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">

    @PwaHead <!-- Inserts PWA manifest headers and meta tags -->

    <title>My App</title>
</head>
```

With the default config on `https://example.com`, the output is:

```html
<!-- PWA  -->
<meta name="theme-color" content="#6777ef"/>
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-status-bar-style" content="default">
<meta name="apple-mobile-web-app-title" content="Laravel PWA">
<meta name="mobile-web-app-capable" content="yes">
<link rel="apple-touch-icon" href="https://example.com/logo.png">
<link rel="manifest" href="https://example.com/manifest.json">
<!-- PWA end -->
```

When `install-button` is `true`, a `<style>` block for the install button follows. The URLs are built with Laravel's `asset()` helper, so they follow your `APP_URL` and the current request. The viewport and charset tags are yours to add.

## 2. `@RegisterServiceWorkerScript`

Add the `@RegisterServiceWorkerScript` directive just before the closing `</body>` tag in your layout file. This registers the background service worker in the client's browser.

```blade
    <script src="/js/app.js"></script>

    @RegisterServiceWorkerScript <!-- Registers service workers on load -->
</body>
</html>
```

It prints two things. First, when `install-button` is `true`, the hidden install button markup (`<div id="install-prompt" class="box-icon">`). Then a `<script>` that checks for `serviceWorker` support and calls `navigator.serviceWorker.register()` for `/sw.js` with the scope `/`, followed by the install button logic. The button is covered in [Install Prompt and Offline Support](./install-prompt.html).

## Checking that it works

Open the site over HTTPS, then open your browser's developer tools. In Chrome, the Application tab shows the manifest values and an active service worker for `sw.js`. Set `'debug' => true` to also see `Service worker registration succeeded:` in the console.

## Common mistakes

- **Wrong letter case.** Blade custom directives are case-sensitive. `@pwahead` or `@pwaHead` is not compiled and shows up as plain text on the page. Write `@PwaHead` and `@RegisterServiceWorkerScript` exactly.
- **Putting `@RegisterServiceWorkerScript` in `<head>`.** It prints a `<div>` for the install button, which belongs in the body. Keep it before `</body>`.
- **Adding the directives to many views.** Put them in the shared layout only. Two copies print two install buttons with the same `id`.
- **Serving the app from a sub-folder.** The script registers with the scope `/` and the service worker falls back to `/offline.html`, so the package expects the app at the root of the domain.

## Related pages

- [Framework Integrations](./frameworks.html) for Livewire and Inertia layouts.
- [Configuration](./configuration.html) for the values the directives print.

---

### App Installation Experience
When both directives are set up on an HTTPS domain, modern browsers will detect the service worker and manifest rules, prompting the user with a native install interface:

![Installing PWA App](https://github.com/user-attachments/assets/5e58a596-3267-42d9-98d5-c48b0f54d3ed)

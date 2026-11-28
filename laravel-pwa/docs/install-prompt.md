---
title: "Install Prompt and Offline Support"
description: "Customize Add to Home Screen install prompts, iOS Safari banner overlays, offline fallback pages, and service worker caching in Laravel."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/install-prompt.md
</div>

# Install Prompt and Offline Support

The package ships two things that users notice: a floating install button and an offline fallback page. This page explains how each one behaves, what HTML it adds, and how to change it. Both depend on the two directives from [Blade Directives](./directives.html) being in your layout.

---

## Add to Home Screen (Install Prompt)

When `'install-button' => true` is enabled in `config/pwa.php`, `@PwaHead` prints the button styles and `@RegisterServiceWorkerScript` prints this markup, hidden until the browser says the app can be installed:

```html
<div id="install-prompt" class="box-icon" style="display: none;" data-mode="install">
    <button id="install-button" class="circle" type="button" aria-label="Install app">
        <img src="https://example.com/logo.png" alt="Install App">
    </button>
    <div class="ios-tip">To install on iPhone or iPad, tap Share in Safari, then choose Add to Home Screen.</div>
</div>
```

The image is the first icon in `manifest.icons`.

### Native Android and Desktop browsers
1. On page load, the script checks whether the app is already running standalone. If it is, the button stays hidden.
2. When the browser fires the `beforeinstallprompt` event, the script keeps the event and shows the floating button in the bottom-right corner.
3. Clicking the button calls the saved event's `prompt()`, which opens the browser's own install dialog.
4. When the browser fires `appinstalled`, the button is hidden again.

### iOS Safari (iPhone and iPad)
iOS Safari does not support the native `beforeinstallprompt` event. To handle this, the package includes user-agent checks:
1. It detects if the visitor is using Safari on an iOS device.
2. If they are running in the browser (not standalone), it shows the button with the `.ios-tip` text, which tells them to tap the **Share** button and choose **Add to Home Screen**.

Browsers that support neither path never show the button.

---

### Injected Styles
The prompt is styled as a floating circle button in the bottom-right:

```css
.box-icon {
    position: fixed;
    bottom: 24px;
    right: 24px;
    z-index: 2147483647;
    max-width: min(320px, calc(100vw - 32px));
}
.box-icon .circle {
    cursor: pointer;
    width: 60px;
    height: 60px;
    background-color: transparent;
    border: 0;
    border-radius: 100%;
}
```

To restyle it, target `#install-prompt`, `.box-icon`, `.box-icon .circle` or `.box-icon .ios-tip` in a stylesheet loaded after `@PwaHead`. To remove the button entirely, set `'install-button' => false`. The service worker still registers.

---

## Offline Fallback Page

The service worker in `public/sw.js` handles offline support. Here is what it does, taken from the published file:

- **On install**, it opens a cache named `offline-cache-v1` and stores `/offline.html`. Nothing else is cached.
- **On a page load** (a navigation request), it tries the network first. If the network fails, it returns the cached `offline.html`.
- **On other requests** (CSS, JavaScript, images, API calls), it returns a cached copy if one exists, otherwise it goes to the network. Since only the offline page is cached, these requests still need the network.
- **On activate**, it deletes every cache whose name is not `offline-cache-v1`.

### Changing the offline page

Edit `public/offline.html`. It is a single file with inline CSS, so it needs no other assets while offline. Browsers that already installed the service worker keep the old cached copy. To push the new page, change `CACHE_NAME` in `public/sw.js` (for example to `offline-cache-v2`). The changed `sw.js` makes the browser install the new worker, and its activate step removes the old cache.

![Offline page fallback](https://github.com/user-attachments/assets/1a80465e-0307-43ac-a1bc-9bca2cf16f8d)

## Common mistakes

- **The button never appears in Chrome.** The browser only fires `beforeinstallprompt` over HTTPS with a valid manifest and a registered service worker, and not when the app is already installed. Check the Application tab in DevTools.
- **Editing `sw.js` and `offline.html`, then running `erag:install-pwa` again.** The command overwrites both with `--force`.
- **Expecting the offline page inside an Inertia or Livewire SPA visit.** Those are background requests, not navigations. See [Framework Integrations](./frameworks.html).

Related: [Configuration](./configuration.html) for `install-button` and the icon list.

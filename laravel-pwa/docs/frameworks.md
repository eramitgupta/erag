---
title: "Livewire and Inertia Integrations"
description: "Integrate Laravel PWA with Livewire, Inertia.js (Vue 3 and React), and traditional Blade views for smooth offline support and install prompts."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/frameworks.md
</div>

# Framework Integrations

`erag/laravel-pwa` works with any Laravel frontend that is served from a Blade layout. That covers plain Blade views, Livewire, and Inertia apps with Vue or React, because Inertia also renders its first page from a Blade root view. In every case you add the same two directives from [Blade Directives](./directives.html) to that one layout. This page explains the small differences per stack.

---

## Blade

Add `@PwaHead` in `<head>` and `@RegisterServiceWorkerScript` before `</body>` of your main layout, for example `resources/views/layouts/app.blade.php`. Every full page load prints the tags and registers the service worker. Browsers keep the existing registration, so registering again on each page is fine.

---

## Livewire Integration

When building SPAs with Livewire (using `wire:navigate`), scripts in layouts can be executed multiple times or lose state during page transitions.

To prevent service worker registration scripts from firing repeatedly, configure the following setting in `config/pwa.php`:

```php
'livewire-app' => true,
```

### What this does
This appends the `data-navigate-once` attribute to the service worker registration scripts when `@RegisterServiceWorkerScript` is compiled:

```html
<script data-navigate-once>
    // service worker registration logic here
</script>
```

With this attribute, Livewire runs the script only on the first page load and skips it on later `wire:navigate` visits. The attribute is only added to the `<script>` tag. The install button markup is printed as usual.

If you don't use `wire:navigate`, every visit is a full page load and you can leave `livewire-app` as `false`.

---

## Inertia.js (Vue and React)

When using Inertia.js, the page does not reload fully on navigating. The main layout (e.g. `app.blade.php`) remains mounted, which makes PWA integration clean.

### Steps
1. Place `@PwaHead` inside the `<head>` tag of your `app.blade.php`:
   ```html
   <head>
       @PwaHead
       @viteReactRefresh
       @vite(['resources/js/app.tsx', "resources/js/Pages/{$page['component']}.tsx"])
   </head>
   ```
2. Place `@RegisterServiceWorkerScript` inside the `<body>` element of your `app.blade.php`:
   ```html
   <body class="font-sans antialiased">
       @inertia
       @RegisterServiceWorkerScript
   </body>
   ```

For a Vue app the root view is the same, without `@viteReactRefresh` and with your Vue entry file in `@vite`. Because Inertia operates as a Single Page App, the service worker registers successfully on mount and stays active as users navigate between pages.

### Offline behavior in Inertia

The bundled service worker only returns `offline.html` for full page loads (navigation requests). Inertia visits after the first page are background requests, so when the device is offline they fail like any other request and the offline page is not shown. Handle that case in your app, for example by listening to Inertia's network error event and showing a message. The guide linked below walks through this.

## Common mistakes

- **Adding the directives to a Vue or React component.** They are Blade directives and only work in `.blade.php` files. Put them in the Inertia root view.
- **Setting `livewire-app` in an Inertia app.** It only matters for Livewire's `wire:navigate` and has no effect elsewhere.
- **Expecting the offline page on every click.** See the section above. Reloading the page while offline does show `offline.html`.

Related: [Install Prompt and Offline Support](./install-prompt.html) and [Configuration](./configuration.html).

::: tip Related guide
[Laravel Inertia PWA with Vue and React](https://erag.in/blog/laravel-inertia-pwa.html) walks through the Inertia v3 root view, offline clicks and an offline banner, and compares this package with vite-plugin-pwa.
:::

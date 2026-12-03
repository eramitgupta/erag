---
title: "Install button"
description: "The install button that appears when the browser offers to install the app, the Add to Home Screen hint on iPhone and iPad, and how to style or turn them off."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/install-button.md
</div>

# Install button

Browsers that can install web apps tell the page when the app is installable. `{{ pwa_scripts() }}` turns that moment into an **Install app** button in the corner of the page, with your app's icon. It needs no code of yours.

## When it appears

The button appears when the browser fires its `beforeinstallprompt` event, which Chrome, Edge and other Chromium browsers fire once the app is installable: a valid manifest, a service worker, and a secure page. Clicking it opens the browser's own install dialog.

The button hides:

- once the app is installed,
- when the page runs as the installed app, in a `standalone`, `fullscreen`, `minimal-ui` or `window-controls-overlay` window,
- and after the user clicks its **×**, until the tab is closed. The choice is kept in the tab's `sessionStorage`.

Browsers that never fire `beforeinstallprompt` don't show the button. Their users install the app from the browser's own menu.

## On iPhone and iPad

Safari on iPhone and iPad has no install prompt. There, the button's place shows a short hint instead:

```text
To install this app, tap Share, then Add to Home Screen.
```

The hint shows in Safari only, not in other browsers on iOS, and not once the app runs from the home screen. It can be dismissed like the button.

## How it looks

The button sits at the bottom right of the page, on a dark rounded bar, in the accent color: Rust orange by default. On screens up to 640 pixels wide, the bar runs across the bottom of the screen.

The image on the button is the first icon shown as it is: the first icon with the purpose `any` or none. With the default icons, that's `/vendor/pwa/icon-192x192.png`.

## Styling it

The install button and the update bar take their colors from three CSS variables. Change them in your own stylesheet:

```css [resources/css/app.css]
#pwa-install,
#pwa-update {
    --pwa-background: #111827;
    --pwa-color: #ffffff;
    --pwa-accent: #0f766e;
}
```

| Variable | Default | Used for |
| --- | --- | --- |
| `--pwa-background` | `#111827` | The bar's background |
| `--pwa-color` | `#fff` | The bar's text and the focus outline |
| `--pwa-accent` | `#ce422b` | The Install app and Reload buttons |

The elements have these classes, for any other change:

| Class | Element |
| --- | --- |
| `.pwa-install` | The install bar, `#pwa-install` |
| `.pwa-install__button` | The Install app button |
| `.pwa-install__hint` | The iPhone and iPad hint |
| `.pwa-update` | The update bar, `#pwa-update` |
| `.pwa-update__reload` | The Reload button |
| `.pwa-dismiss` | The **×** buttons |

## Turning it off

```ini [.env]
PWA_INSTALL_BUTTON=false
```

This leaves out the button and the iPhone and iPad hint. The service worker still registers, and browsers still offer installation from their own menus. With both `PWA_INSTALL_BUTTON` and `PWA_UPDATE_PROMPT` off, `pwa_scripts()` prints no `<style>` either.

## Common mistakes

- **Expecting the button in every browser.** Only browsers that fire `beforeinstallprompt` show it. In Firefox, and in Safari on a Mac, users install from the browser's menu where it offers one.
- **Testing in a browser where the app is already installed.** The button stays hidden. Uninstall the app, or use a new browser profile.
- **Testing after dismissing it.** The **×** hides it in that tab. Open the page in a new tab to see it again.
- **No button on `http://` over the network.** The page isn't a secure context, so the browser doesn't consider the app installable. Use HTTPS, or `localhost`.
- **Styles in the wrong place.** The package's own styles come at the end of `<body>`. Use the `#pwa-install` selector, as above, so your values win however your stylesheet is ordered.

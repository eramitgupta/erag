---
title: "Head tags"
description: "The provider adds theme-color, the Apple web app tags, a favicon link for each icon, the Apple touch icon and the manifest link to every page's head."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/head-tags.md
</div>

# Head tags

Browsers find the manifest and the icons through tags in the page's `<head>`. The service provider registers them as head defaults, so every page gets them without any code in your handlers. You only need a root view that prints the head.

## Printing the head

A plain view prints the head with `{{ head() }}`:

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

In an Inertia application, `{{ inertia_head }}` prints the same tags:

```html [resources/views/app.html]
<head>
    <meta charset="utf-8">
    <meta name="viewport" content="width=device-width, initial-scale=1">
    {{ inertia_head }}
</head>
```

## The tags

Without any settings, a page's head gets:

```html
<meta name="theme-color" content="#ce422b">
<meta name="mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-status-bar-style" content="default">
<meta name="apple-mobile-web-app-title" content="Laravel">
<link rel="manifest" href="/manifest.json">
<link rel="icon" href="/vendor/pwa/icon-192x192.png" sizes="192x192" type="image/png">
<link rel="icon" href="/vendor/pwa/icon-512x512.png" sizes="512x512" type="image/png">
<link rel="apple-touch-icon" href="/vendor/pwa/icon-192x192.png">
```

## Where each value comes from

| Tag | Value |
| --- | --- |
| `theme-color` | `theme_color`, from `PWA_THEME_COLOR` |
| `mobile-web-app-capable`, `apple-mobile-web-app-capable` | Always `yes` |
| `apple-mobile-web-app-status-bar-style` | Always `default` |
| `apple-mobile-web-app-title` | `short_name` when it's set, otherwise `name` |
| `<link rel="manifest">` | Always `/manifest.json` |
| `<link rel="icon">` | One for each icon shown as it is, with the purpose `any` or none, with its `sizes` and `type` |
| `<link rel="apple-touch-icon">` | The 180x180 icon when there's one, with `sizes="180x180"`; otherwise the first icon shown as it is |

Maskable and monochrome icons don't become favicons: platforms crop or tint them, so they'd look wrong in a browser tab.

## With your own icons

The tags follow the icons you [configure](manifest-and-icons.md#setting-your-own-icons). With these settings:

```rust [src/app.rs]
use erag_pwa::{Config, IconPurpose, ManifestIcon};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            let pwa = config.section_mut::<Config>();
            pwa.short_name = Some("Book".to_owned());
            pwa.theme_color = "#111111".to_owned();
            pwa.icons = vec![
                ManifestIcon::new("/images/maskable.png", "512x512", "image/png").purpose(IconPurpose::Maskable),
                ManifestIcon::new("/images/icon.svg", "any", "image/svg+xml"),
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-180.png", "180x180", "image/png"),
            ];
        })
}
```

the head gets an SVG favicon, two PNG favicons and the 180x180 Apple touch icon. The maskable icon isn't a favicon:

```html
<meta name="theme-color" content="#111111">
<meta name="mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-capable" content="yes">
<meta name="apple-mobile-web-app-status-bar-style" content="default">
<meta name="apple-mobile-web-app-title" content="Book">
<link rel="manifest" href="/manifest.json">
<link rel="icon" href="/images/icon.svg" sizes="any" type="image/svg+xml">
<link rel="icon" href="/images/icon-192.png" sizes="192x192" type="image/png">
<link rel="icon" href="/images/icon-180.png" sizes="180x180" type="image/png">
<link rel="apple-touch-icon" href="/images/icon-180.png" sizes="180x180">
```

## Common mistakes

- **A root view without `{{ head() }}` or `{{ inertia_head }}`.** The tags are registered but never printed, so browsers find no manifest.
- **A `<link rel="manifest">` of your own in the root view.** The package already prints one; two manifest links point browsers at two files.
- **A `favicon.ico` you expected to win.** Browsers prefer the `<link rel="icon">` tags over `/favicon.ico`. To change the tab icon, change the configured icons.
- **Expecting the maskable icon in the tab.** Only icons shown as they are become favicons. Add an `any` icon in the size you want.

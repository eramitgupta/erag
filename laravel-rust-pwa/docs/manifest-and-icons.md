---
title: "Manifest and icons"
description: "The web app manifest at /manifest.json: its members, any number of icons with their purposes, screenshots for the richer install dialog, and shortcuts."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/manifest-and-icons.md
</div>

# Manifest and icons

The web app manifest tells browsers how to install and show your application: its name, colors, icons and the page it opens. The package builds it from your [settings](configuration.md) and serves it at `/manifest.json`, as `application/manifest+json`. Members that aren't set, and empty lists, are left out of the JSON.

## The default manifest

Without any settings:

```json [/manifest.json]
{
    "id": "/",
    "name": "Laravel",
    "start_url": "/",
    "scope": "/",
    "display": "standalone",
    "theme_color": "#ce422b",
    "background_color": "#ce422b",
    "icons": [
        {
            "src": "/vendor/pwa/icon-192x192.png",
            "sizes": "192x192",
            "type": "image/png"
        },
        {
            "src": "/vendor/pwa/icon-512x512.png",
            "sizes": "512x512",
            "type": "image/png"
        },
        {
            "src": "/vendor/pwa/icon-maskable-512x512.png",
            "sizes": "512x512",
            "type": "image/png",
            "purpose": "maskable"
        }
    ]
}
```

The text members come from the `PWA_*` variables, such as `PWA_NAME` and `PWA_THEME_COLOR`: see [Configuration](configuration.md#the-manifest). This page covers the members you set in code: icons, screenshots and shortcuts.

## Setting your own icons

Put the image files in `public/`, and list them in `with_config`. An icon's `src` is its URL: `/images/icon-192.png` for `public/images/icon-192.png`.

The smallest set that installs is a 192x192 and a 512x512 icon:

```rust [src/app.rs]
use erag_pwa::{Config, ManifestIcon};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<Config>().icons = vec![
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
            ];
        })
}
```

That set starts, but without a maskable icon the provider reports a [`NoMaskableIcon` warning](configuration.md#checks-at-boot). A complete set adds a maskable icon for Android, an SVG favicon, an Apple touch icon and a monochrome icon:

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
            config.section_mut::<Config>().icons = vec![
                // Favicons, and the manifest's icons shown as they are.
                ManifestIcon::new("/images/icon.svg", "any", "image/svg+xml"),
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
                // The Apple touch icon.
                ManifestIcon::new("/images/apple-touch-icon.png", "180x180", "image/png"),
                // Android crops maskable icons to its own shape.
                ManifestIcon::new("/images/icon-maskable-192.png", "192x192", "image/png")
                    .purpose(IconPurpose::Maskable),
                ManifestIcon::new("/images/icon-maskable-512.png", "512x512", "image/png")
                    .purpose(IconPurpose::Maskable),
                // A single color with transparency, which platforms tint.
                ManifestIcon::new("/images/icon-monochrome.svg", "any", "image/svg+xml")
                    .purpose(IconPurpose::Monochrome),
            ];
        })
}
```

Setting `icons` replaces the default icons: the package's files are no longer used.

### ManifestIcon

`ManifestIcon::new(src, sizes, type)` is an icon in the manifest's `icons`, or in a [shortcut's](#shortcuts):

| Field | Manifest member | Description |
| --- | --- | --- |
| `src` | `src` | The icon's URL, such as `/images/icon-192.png` for `public/images/icon-192.png` |
| `sizes` | `sizes` | Such as `192x192`, several separated by spaces, or `any` for an SVG |
| `mime_type` | `type` | Such as `image/png` or `image/svg+xml` |
| `purpose` | `purpose` | Set with `.purpose(..)`. Left out, it means `any` |

### Purposes

| `IconPurpose` | Manifest value | Use |
| --- | --- | --- |
| `Any` | `any` | Shown as it is. The default when no purpose is set |
| `Maskable` | `maskable` | Has a safe zone, the middle 80%, so platforms may crop it to a circle or a rounded square. Android uses it for the home screen |
| `Monochrome` | `monochrome` | A single color with transparency, which platforms may tint |

The boot check needs icons shown as they are: a 192x192 and a 512x512 icon with the purpose `any` or none. An SVG with the sizes `any` covers both. Maskable and monochrome icons don't count.

## Where the icons are used

You configure the icons once, and the package uses them everywhere:

- **The manifest** lists every icon.
- **Favicon links:** every icon shown as it is becomes a `<link rel="icon">` with its sizes and type. See [Head tags](head-tags.md).
- **The Apple touch icon** is the 180x180 icon when there's one, otherwise the first icon shown as it is.
- **The install button** shows the first icon shown as it is.
- **The offline page** shows the first icon shown as it is in its browser tab.
- **The service worker** precaches every icon on this site, so they load offline. Icons on other sites, such as a CDN, aren't precached.

## The default icons

Until you set `icons`, the package uses its own "PWA" logo in Rust orange, served at `/vendor/pwa/`:

| File | Size | Purpose |
| --- | --- | --- |
| `/vendor/pwa/icon-192x192.png` | 192x192 | `any` |
| `/vendor/pwa/icon-512x512.png` | 512x512 | `any` |
| `/vendor/pwa/icon-maskable-512x512.png` | 512x512 | `maskable` |

### Replacing the files

To use your own images without any code, put files with the same names in `public/vendor/pwa/`. They replace the package's files:

```text
public/vendor/pwa/icon-192x192.png
public/vendor/pwa/icon-512x512.png
public/vendor/pwa/icon-maskable-512x512.png
```

Browsers that already cached the old files keep them until the cache version changes: set a new [`PWA_CACHE_VERSION`](service-worker.md#cache-versions).

### Extending the default icons

`erag_pwa::default_icons()` returns the default icons, to keep them and add more:

```rust [src/app.rs]
use erag_pwa::{Config, ManifestIcon};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            let mut icons = erag_pwa::default_icons();
            icons.push(ManifestIcon::new("/images/apple-touch-icon.png", "180x180", "image/png"));

            config.section_mut::<Config>().icons = icons;
        })
}
```

## Screenshots

Chrome shows screenshots in a richer install dialog. Give at least one `wide` screenshot, for desktops and tablets in landscape, and one `narrow` one, for phones. `Screenshot::new(src, sizes, type)` takes a `.form_factor(..)` and a `.label(..)` for screen readers:

```rust [src/app.rs]
use erag_pwa::{Config, FormFactor, Screenshot};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<Config>().screenshots = vec![
                Screenshot::new("/images/screenshot-wide.png", "1280x720", "image/png")
                    .form_factor(FormFactor::Wide)
                    .label("The dashboard on a desktop"),
                Screenshot::new("/images/screenshot-narrow.png", "720x1280", "image/png")
                    .form_factor(FormFactor::Narrow)
                    .label("The dashboard on a phone"),
            ];
        })
}
```

In the manifest:

```json [/manifest.json]
"screenshots": [
    {
        "src": "/images/screenshot-wide.png",
        "sizes": "1280x720",
        "type": "image/png",
        "form_factor": "wide",
        "label": "The dashboard on a desktop"
    },
    {
        "src": "/images/screenshot-narrow.png",
        "sizes": "720x1280",
        "type": "image/png",
        "form_factor": "narrow",
        "label": "The dashboard on a phone"
    }
]
```

## Shortcuts

Shortcuts are pages that the installed app's icon menu opens directly, such as on a long press of the icon. `Shortcut::new(name, url)` takes a `.short_name(..)` for small menus, a `.description(..)` and any number of `.icon(..)`, 96x96 or larger. Its URL must be within the scope:

```rust [src/app.rs]
use erag_pwa::{Config, ManifestIcon, Shortcut};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            config.section_mut::<Config>().shortcuts = vec![
                Shortcut::new("New booking", "/bookings/create")
                    .short_name("Book")
                    .description("Book a table")
                    .icon(ManifestIcon::new("/images/shortcut-book.png", "96x96", "image/png")),
                Shortcut::new("Bookings", "/bookings"),
            ];
        })
}
```

In the manifest:

```json [/manifest.json]
"shortcuts": [
    {
        "name": "New booking",
        "short_name": "Book",
        "description": "Book a table",
        "url": "/bookings/create",
        "icons": [
            {
                "src": "/images/shortcut-book.png",
                "sizes": "96x96",
                "type": "image/png"
            }
        ]
    },
    {
        "name": "Bookings",
        "url": "/bookings"
    }
]
```

## Everything together

One `with_config` can set every member. The settings you don't set keep their `.env` values and defaults:

```rust [src/app.rs]
use erag_pwa::{
    Config, DisplayMode, DisplayOverride, FormFactor, IconPurpose, ManifestIcon, Screenshot, Shortcut,
};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            let pwa = config.section_mut::<Config>();

            pwa.name = "Bookings & Co".to_owned();
            pwa.short_name = Some("Bookings".to_owned());
            pwa.description = Some("Book a table in seconds.".to_owned());
            pwa.display = DisplayMode::Standalone;
            pwa.display_override = vec![DisplayOverride::WindowControlsOverlay];
            pwa.theme_color = "#0f766e".to_owned();
            pwa.background_color = "#ffffff".to_owned();

            pwa.icons = vec![
                ManifestIcon::new("/images/icon.svg", "any", "image/svg+xml"),
                ManifestIcon::new("/images/icon-192.png", "192x192", "image/png"),
                ManifestIcon::new("/images/icon-512.png", "512x512", "image/png"),
                ManifestIcon::new("/images/icon-maskable-512.png", "512x512", "image/png")
                    .purpose(IconPurpose::Maskable),
            ];
            pwa.screenshots = vec![
                Screenshot::new("/images/screenshot-wide.png", "1280x720", "image/png")
                    .form_factor(FormFactor::Wide),
                Screenshot::new("/images/screenshot-narrow.png", "720x1280", "image/png")
                    .form_factor(FormFactor::Narrow),
            ];
            pwa.shortcuts = vec![Shortcut::new("New booking", "/bookings/create")];
        })
}
```

## Common mistakes

- **A file path instead of a URL.** Write `/images/icon-192.png`, not `public/images/icon-192.png`.
- **Sizes without both numbers.** Write `192x192`, not `192`. A PNG listed as `192` covers no size, so the boot check fails.
- **Only maskable icons.** They don't count for the boot check. Add icons shown as they are, with the purpose `any` or none.
- **An icon file that doesn't exist.** The boot check reads the settings, not the files. A missing file makes the service worker fail to install, because every precached URL must load, and Chrome reports the icon in **Application → Manifest**.
- **Icons on a CDN.** They work in the manifest, but they aren't precached, so they don't load offline.

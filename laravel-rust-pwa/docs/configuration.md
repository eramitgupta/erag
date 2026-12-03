---
title: "Configuration"
description: "The package works with zero configuration. Change the manifest, the service worker and the page script with PWA_* variables or in with_config."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/configuration.md
</div>

# Configuration

The package works with zero configuration: register the service provider and every setting has its default. The settings are the `erag_pwa::Config` section. Text settings read `PWA_*` variables from `.env`, and every setting is also a field you can set in `with_config`. Icons, screenshots and shortcuts are set in code only.

## Environment variables

Set only what you need. For example, a name, a short name for the home screen, and the app's colors:

```ini [.env]
PWA_NAME="Bookings & Co"
PWA_SHORT_NAME=Bookings
PWA_DESCRIPTION="Book a table in seconds."
PWA_THEME_COLOR="#0f766e"
PWA_BACKGROUND_COLOR="#ffffff"
```

### The manifest

| Variable | Field | Default | Manifest member |
| --- | --- | --- | --- |
| `PWA_ID` | `id` | `/` | `id`, which identifies the installed app. Keep it once the app is published |
| `PWA_NAME` | `name` | `APP_NAME`, else `Laravel` | `name`, shown when the app is installed and launched |
| `PWA_SHORT_NAME` | `short_name` | not set | `short_name`, shown under the app's icon |
| `PWA_DESCRIPTION` | `description` | not set | `description` |
| `PWA_START_URL` | `start_url` | `/` | `start_url`, the page the installed app opens. It must be within the scope |
| `PWA_SCOPE` | `scope` | `/` | `scope`, the pages that belong to the app and that the service worker controls |
| `PWA_DISPLAY` | `display` | `standalone` | `display`: `fullscreen`, `standalone`, `minimal-ui` or `browser` |
| `PWA_DISPLAY_OVERRIDE` | `display_override` | not set | `display_override`, comma-separated, tried in order before `display`: `window-controls-overlay`, `tabbed`, `fullscreen`, `standalone`, `minimal-ui` or `browser` |
| `PWA_ORIENTATION` | `orientation` | not set | `orientation`: `any`, `natural`, `landscape`, `landscape-primary`, `landscape-secondary`, `portrait`, `portrait-primary` or `portrait-secondary` |
| `PWA_LANG` | `lang` | not set | `lang`, the language of the manifest's text, such as `en-US` |
| `PWA_DIR` | `dir` | not set | `dir`: `ltr`, `rtl` or `auto` |
| `PWA_THEME_COLOR` | `theme_color` | `#ce422b` (Rust orange) | `theme_color`, also the page's `theme-color` tag |
| `PWA_BACKGROUND_COLOR` | `background_color` | `#ce422b` (Rust orange) | `background_color`, for the splash screen |
| `PWA_CATEGORIES` | `categories` | not set | `categories`, comma-separated, such as `business, productivity` |
| | `icons` | the default icons | `icons`, set in code |
| | `screenshots` | not set | `screenshots`, set in code |
| | `shortcuts` | not set | `shortcuts`, set in code |

A setting that isn't set, or is empty, is left out of the manifest.

### The service worker and the page

| Variable | Field | Default | Description |
| --- | --- | --- | --- |
| `PWA_PRECACHE` | `precache` | not set | Paths on this site to cache when the service worker installs, comma-separated, such as `/, /css/app.css` |
| `PWA_CACHE_VERSION` | `cache_version` | `v1` | Part of the cache names. Change it to drop every cached file |
| `PWA_INSTALL_BUTTON` | `install_button` | `true` | Whether the install button and the iOS hint appear |
| `PWA_UPDATE_PROMPT` | `update_prompt` | `true` | Whether the update bar appears when a new version is ready |

The page script logs to the browser console when `APP_DEBUG` is `true`.

## Changing settings in code

Take the package's section with `section_mut` inside `with_config`. The settings you don't touch keep their `.env` values and defaults:

```rust [src/app.rs]
use erag_pwa::Config;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            let pwa = config.section_mut::<Config>();
            pwa.short_name = Some("Bookings".to_owned());
            pwa.theme_color = "#0f766e".to_owned();
        })
}
```

The application's `with_config` runs after the provider has read the `PWA_*` variables, so a value set in code replaces the variable's.

Keyword settings are typed. Use the enums from `erag_pwa`:

```rust [src/app.rs]
use erag_pwa::{Config, DisplayMode, DisplayOverride, Orientation, TextDirection};
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
        .with_config(|config, _| {
            let pwa = config.section_mut::<Config>();
            pwa.display = DisplayMode::MinimalUi;
            pwa.display_override = vec![DisplayOverride::WindowControlsOverlay, DisplayOverride::Standalone];
            pwa.orientation = Some(Orientation::Portrait);
            pwa.lang = Some("en-US".to_owned());
            pwa.dir = Some(TextDirection::Ltr);
            pwa.categories = vec!["food".to_owned(), "lifestyle".to_owned()];
            pwa.precache = vec!["/".to_owned(), "/css/app.css".to_owned()];
        })
}
```

Icons, screenshots and shortcuts are set the same way: see [Manifest and icons](manifest-and-icons.md).

## Keywords and lists

Keywords are read in any letter case: `PWA_DISPLAY=Minimal-UI` is `minimal-ui`. A value that isn't a keyword stops the application from starting, with the valid values in the error. With `PWA_DISPLAY=window`:

```text
the environment is invalid:
  - `PWA_DISPLAY` is set to `window`, which is invalid: expected `fullscreen`, `standalone`, `minimal-ui` or `browser`
```

`PWA_DISPLAY_OVERRIDE`, `PWA_CATEGORIES` and `PWA_PRECACHE` are comma-separated, and the spaces around each item are ignored:

```ini [.env]
PWA_DISPLAY_OVERRIDE=window-controls-overlay, standalone
PWA_CATEGORIES=food, lifestyle
PWA_PRECACHE=/, /css/app.css, /js/app.js
```

## Checks at boot

The provider checks the settings when the application starts. These stop it, with an error that names the setting to fix:

**No 192x192 or 512x512 icon with the purpose `any`.** Browsers need both to install the app. An SVG icon with the sizes `any` covers both.

```text
booting `erag_pwa::provider::PwaServiceProvider` failed: the web app manifest has no 512x512 icon with the purpose `any`, so browsers can't install the app. Add one to `Config::icons` in `with_config`, or leave `icons` empty to use the package's icons
```

**A precached URL that isn't a path on this site,** such as a CDN address. Precached paths start with `/`.

```text
booting `erag_pwa::provider::PwaServiceProvider` failed: `https://cdn.example.com/app.js` in `PWA_PRECACHE` isn't a path on this site. Precached URLs start with `/`, such as `/css/app.css`
```

**A `start_url` outside the `scope`.**

```text
booting `erag_pwa::provider::PwaServiceProvider` failed: the start URL `/home` isn't within the scope `/app/`, so browsers ignore the scope. Change `PWA_START_URL` or `PWA_SCOPE`
```

A missing maskable icon doesn't stop the application, because the app still installs; Android then shows the icon shrunk inside a white circle. The provider reports it as a `NoMaskableIcon` warning through the framework's error reporting, which logs it, and the application starts. The package's default icons include a maskable one.

## Common mistakes

- **Changing `PWA_ID` after the app is published.** Browsers use the `id` to recognize an installed app, so a new `id` is a different app.
- **A `start_url` outside the `scope`,** such as `PWA_START_URL=/dashboard` with `PWA_SCOPE=/app/`. The application doesn't start; put the start URL inside the scope.
- **A full URL in `PWA_PRECACHE`.** Only paths on this site can be precached: write `/css/app.css`, not `https://example.com/css/app.css`.
- **Expecting `with_config` icons to merge with the defaults.** Setting `icons` replaces the default icons. To keep them and add more, start from [`erag_pwa::default_icons()`](manifest-and-icons.md#extending-the-default-icons).

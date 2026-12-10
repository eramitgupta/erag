---
title: "Installation"
description: "Add the crate with cargo add, register PwaServiceProvider in src/app.rs and print pwa_scripts() in your root view."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/installation.md
</div>

# Installation

Three steps make an application installable: add the crate, register its service provider, and print the scripts in your root view. There's no install command and no file to publish.

## Requirements

- Rust 1.99 or newer.
- A Laravel for Rust application on `laravel-rust` 0.3, with its `minijinja` feature, which is on by default.
- HTTPS in production. Browsers only run service workers on secure pages; `localhost` counts as secure during development.

## Adding the crate

```sh [Terminal]
cargo add laravel-rust-pwa
```

This adds the crate to `Cargo.toml`:

```toml [Cargo.toml]
[dependencies]
laravel-rust-pwa = "0.0.3"
```

To use a local copy of the package instead, such as a clone next to your application, give `cargo add` its path:

```sh [Terminal]
cargo add --path ../laravel-rust-pwa
```

The library is imported as `erag_pwa`.

The crate's default `templates` feature adds the `pwa_scripts()` template function, and turns on `laravel-rust`'s `minijinja` feature for it. Keep the default features unless your application renders its pages without templates.

## Registering the service provider

Add the provider in your application's `Application::configure()`:

```rust [src/app.rs]
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(erag_pwa::PwaServiceProvider);
        })
}
```

The provider:

- reads the `PWA_*` variables into the package's [configuration](configuration.md),
- adds the routes `/manifest.json`, `/sw.js` and `/offline.html`, and the default icons at `/vendor/pwa/`,
- adds the [head tags](head-tags.md) to every page,
- adds the `pwa_scripts()` template function and the `pwa::offline` view,
- adds the `erag:update-manifest` [command](updating-the-manifest.md),
- and [checks the settings](configuration.md#checks-at-boot) when the application starts.

## Printing the scripts

Add `{{ pwa_scripts() }}` right before `</body>` in your root view. The root view must also print the head, with `{{ head() }}`, or with `{{ inertia_head }}` in an Inertia application:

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

[The pwa_scripts() line](pwa-scripts.md) shows the plain and the Inertia root view, and what the line prints.

## Checking the installation

List the routes. The package's three routes come first, followed by your application's own:

```sh [Terminal]
laravel route:list
```

```text
Method         URI                 Handler
GET|HEAD       /manifest.json      erag_pwa::routes::manifest
GET|HEAD       /sw.js              erag_pwa::routes::service_worker
GET|HEAD       /offline.html       erag_pwa::routes::offline
```

Then start the application, open it on `localhost` in Chrome, and open DevTools:

1. **Application → Manifest** shows the app's name and icons, and no installability errors.
2. **Application → Service workers** shows `/sw.js` activated and running, for the scope `/`.
3. With **Network → Offline** checked, reloading the page shows the offline page.

Open `/manifest.json` to see the manifest itself. Without any settings, it's:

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

The name is your `APP_NAME` when it's set; `Laravel` is the default when neither `PWA_NAME` nor `APP_NAME` is set.

## Common mistakes

- **No `{{ pwa_scripts() }}` in the root view.** The manifest and the head tags are there, but the service worker never registers and the install button never appears.
- **A root view that doesn't print the head.** Without `{{ head() }}` or `{{ inertia_head }}`, the page has no manifest link, so browsers don't see the app as installable.
- **The crate's default features turned off.** Without the `templates` feature, the `pwa_scripts()` function doesn't exist and the view fails to render. Call `erag_pwa::scripts()` instead, or keep the default features.
- **Testing on a network address over plain HTTP,** such as `http://192.168.1.20:8000` from a phone. That isn't a secure context, so the service worker doesn't register. Use `localhost`, or HTTPS. See [troubleshooting](troubleshooting.md#https-and-secure-contexts).

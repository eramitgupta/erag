---
title: "Testing"
description: "Test the manifest, the service worker, the offline page, the head tags and the boot checks with #[laravel::test], then check the app in the browser."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/testing.md
</div>

# Testing

## Introduction

The package's routes are ordinary routes, so test them with the framework's test client and `#[laravel::test]`. These examples assume an application created with `laravel new`, whose `src/testing.rs` provides the test application, and a root view that prints the head and `{{ pwa_scripts() }}`.

## Testing the routes

```rust [tests/pwa.rs]
use laravel::testing::prelude::*;

#[laravel::test]
async fn serves_the_manifest(app: Application) {
    app.get("/manifest.json")
        .await
        .assert_ok()
        .assert_header("content-type", "application/manifest+json");
}

#[laravel::test]
async fn serves_the_service_worker(app: Application) {
    app.get("/sw.js")
        .await
        .assert_ok()
        .assert_header("content-type", "text/javascript")
        .assert_header("cache-control", "no-cache")
        .assert_see_html(r#"const OFFLINE_URL = "/offline.html";"#);
}

#[laravel::test]
async fn serves_the_offline_page(app: Application) {
    app.get("/offline.html")
        .await
        .assert_ok()
        .assert_view_is("pwa::offline")
        .assert_see_html("<h1>You're offline</h1>");
}
```

## Testing a page

A page that renders your root view gets the head tags and the scripts. `assert_head` checks the head:

```rust [tests/pwa.rs]
use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_link_the_manifest(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_head()
        .meta("mobile-web-app-capable", "yes")
        .link("manifest", "/manifest.json");
}

#[laravel::test]
async fn pages_register_the_service_worker(app: Application) {
    app.get("/")
        .await
        .assert_see_html(r#"<div id="pwa-install" class="pwa-install" data-mode="install" hidden>"#)
        .assert_see_html("navigator.serviceWorker.register(options.serviceWorker, { scope: options.scope })");
}
```

## Testing with other settings

Build a test application with the variables you want, and name it in `#[laravel::test(app = ...)]`:

```rust [tests/pwa.rs]
use laravel::testing::prelude::*;

fn with_an_app_scope() -> Application {
    app::testing::configure()
        .with_envs([("PWA_START_URL", "/app/"), ("PWA_SCOPE", "/app/")])
        .create()
}

#[laravel::test(app = with_an_app_scope)]
async fn the_service_worker_registers_for_the_scope(app: Application) {
    app.get("/").await.assert_see_html(r#""scope": "/app/""#);
}
```

To check the manifest your settings build, without a request, read it from the configuration. A test that names its application with `app = ...` runs inside it, even without an `Application` argument:

```rust [tests/pwa.rs]
use erag_pwa::{Config, DisplayMode};

#[laravel::test(app = app::testing::create)]
async fn the_app_opens_in_its_own_window() {
    let manifest = laravel::config().section::<Config>().manifest();

    assert_eq!(manifest.display, DisplayMode::Standalone);
    assert!(manifest.icons.iter().any(|icon| icon.covers("512x512")));
}
```

## Testing the boot checks

The provider checks the settings when the application boots. A test that boots the application catches a missing icon or a wrong scope before a deploy does:

```rust [tests/pwa.rs]
#[laravel::test]
async fn the_application_boots_with_its_pwa_settings() {
    app::testing::create().boot().await.expect("the application boots");
}

#[laravel::test]
async fn a_start_url_outside_the_scope_stops_the_application() {
    let error = app::testing::configure()
        .with_envs([("PWA_START_URL", "/home"), ("PWA_SCOPE", "/app/")])
        .create()
        .boot()
        .await
        .expect_err("the application doesn't boot");

    assert!(format!("{error:#}").contains("isn't within the scope"));
}
```

## Checking in the browser

Tests check what the server sends. Check what the browser does in Chrome's DevTools, on `localhost`:

1. **Application → Manifest** shows the name, the icons and the screenshots, and lists any installability errors.
2. **Application → Service workers** shows `/sw.js` activated and running. While you work on the app, check **Update on reload** so each reload installs the newest version.
3. **Application → Cache storage** lists the caches, `erag-pwa-precache-…` and `erag-pwa-runtime-…`, and what's in them.
4. **Network → Offline**, then a reload: precached pages open from the cache, and other pages show the offline page.
5. **Application → Storage → Clear site data** starts again from a first visit.

### On a phone

A phone that opens your computer's address over the network, such as `http://192.168.1.20:8000`, isn't in a secure context, so nothing registers. Use HTTPS, or connect an Android phone by USB and use Chrome's port forwarding, in `chrome://inspect`, so the phone reaches the app at `localhost`.

## Common mistakes

- **Tests that write `public/manifest.json`.** `Manifest::save()` and `erag:update-manifest` write into your application's `public/` directory, and the file then replaces the configured manifest. Read the manifest with `Config::manifest()` in tests instead.
- **Checking the browser with an old service worker.** The new version waits. Check **Update on reload**, or click **skipWaiting** in **Application → Service workers**.
- **Testing offline on a first visit.** The service worker installs in the background. Wait until it's activated before you go offline.

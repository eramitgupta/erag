---
title: "Updating the manifest"
description: "Write the manifest to public/manifest.json with the erag:update-manifest command, or change it in code with Config::manifest and Manifest::save."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-rust-pwa/docs/updating-the-manifest.md
</div>

# Updating the manifest

`/manifest.json` normally comes straight from your settings, so changing a `PWA_*` variable or `with_config` is all it takes to change the manifest. When you want a manifest file you can see, commit or edit, the package writes one to `public/manifest.json`, from the command line or from code.

## Which manifest is served

`/manifest.json` serves `public/manifest.json` when that file exists, as `application/manifest+json`. Otherwise it serves the manifest your settings describe. Delete `public/manifest.json` to go back to the settings.

## The erag:update-manifest command

The command writes the configured manifest to `public/manifest.json`, replacing the file when it exists:

```sh [Terminal]
laravel erag:update-manifest
```

```text
◆ The manifest was written to public/manifest.json.
```

The file holds the same JSON that `/manifest.json` serves from the settings, indented with four spaces. Run the command again after changing the settings, or the file keeps the old values.

## Changing the manifest in code

`Config::manifest()` returns the configured manifest as a `Manifest`, with a typed field for every member. Change the fields, then `save()` writes it to `public/manifest.json`:

```rust
use erag_pwa::Config;

async fn rename_the_app() -> laravel::Result<()> {
    let mut manifest = laravel::config().section::<Config>().manifest();
    manifest.name = "Bookings".to_owned();
    manifest.short_name = Some("Book".to_owned());

    manifest.save().await
}
```

Every member is a field, with the same types as the settings:

```rust
use erag_pwa::{Config, DisplayMode, Shortcut};

async fn open_in_fullscreen() -> laravel::Result<()> {
    let mut manifest = laravel::config().section::<Config>().manifest();
    manifest.display = DisplayMode::Fullscreen;
    manifest.shortcuts.push(Shortcut::new("Inbox", "/inbox"));

    manifest.save().await
}
```

Call these from your own code while the application runs, such as from a command or a request handler. `save()` returns an error when the file can't be written, such as when the `public` directory isn't writable. The message names the file's full path:

```text
the manifest can't be written to `/srv/app/public/manifest.json`
```

### Reading the JSON

`to_json()` returns the manifest as JSON without writing anything, the same text that `save()` writes:

```rust
use erag_pwa::Config;

fn manifest_json() -> String {
    laravel::config().section::<Config>().manifest().to_json()
}
```

## After writing the file

Installed apps get the manifest through the service worker, which caches it. The service worker's cache version follows the configured manifest, not the file. When the file differs from the settings, such as after a `save()` with a new name, set a new cache version so installed apps fetch the new file:

```ini [.env]
PWA_CACHE_VERSION=v2
```

## Common mistakes

- **A forgotten `public/manifest.json`.** While the file exists, changes to the settings don't reach `/manifest.json`. Run `laravel erag:update-manifest` again, or delete the file.
- **Looking for `Pwa::update`.** The package has no such function. Use `Config::manifest()` and `Manifest::save()`, or the command.
- **A changed file that installed apps don't pick up.** They read the cached copy. Set a new `PWA_CACHE_VERSION`.
- **Editing the file by hand, then running the command.** The command replaces the whole file with the configured manifest.

---
title: "Installation and Setup Guide"
description: "Install erag/laravel-pwa using Composer, publish assets, generate default manifest files, and register service workers in your Laravel app."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/installation.md
</div>

# Installation

Install the package with Composer, publish its files with one Artisan command, then write the manifest from your config. This page covers each step, what the commands print, and the mistakes people run into. If you are new to the package, read the [Introduction](./introduction.html) first.

## Requirements

The package's `composer.json` requires PHP 8.0 or newer and `illuminate/support` 8.12 up to 13.x, so it installs on Laravel 8, 9, 10, 11, 12 and 13. Your site must be served over HTTPS for the service worker to register. `localhost` is treated as secure by browsers, so local development works without a certificate.

## 1. Install the package

Require the package via Composer:

```bash
composer require erag/laravel-pwa
```

## 2. Register Service Provider

### Laravel 11, 12, and 13

Manual registration is optional as Laravel package discovery automatically registers the service provider. If you prefer manual configuration, add the provider class inside `bootstrap/providers.php`:

```php
use EragLaravelPwa\EragLaravelPwaServiceProvider;

return [
    // ...
    EragLaravelPwaServiceProvider::class,
];
```

### Laravel 8, 9, and 10

Package discovery registers the provider here too. If you have turned discovery off, add the provider class inside the `providers` array in `config/app.php`:

```php
'providers' => [
    // ...
    EragLaravelPwa\EragLaravelPwaServiceProvider::class,
],
```

The provider also registers the `PWA` alias for the facade and the `pwa()` helper, so you don't need to add them yourself.

## 3. Publish the files

Run the installation command:

```bash
php artisan erag:install-pwa
```

It runs `vendor:publish` five times with `--force`, once for each file:

| Publish tag | File written |
| ----------- | ------------ |
| `erag:publish-pwa-config` | `config/pwa.php` |
| `erag:publish-manifest` | `public/manifest.json` |
| `erag:publish-offline` | `public/offline.html` |
| `erag:publish-sw` | `public/sw.js` |
| `erag:publish-logo` | `public/logo.png` |

Between Laravel's own publish lines, the command prints these messages. The first line follows the config publish, even though it says `manifest.json`:

```text
manifest.json file is published ✔
manifest.json file is published ✔
offline.html file is published ✔
sw.js file is published ✔
logo is published ✔
Greeting!.. Enjoy Laravel PWA 🎉
```

## 4. Write the manifest from your config

The published `manifest.json` is a starter file with black colors. Write it from `config/pwa.php` so the two match:

```bash
php artisan erag:update-manifest
```

On success it prints `✅ Manifest JSON updated successfully.` Run it again whenever you change the `manifest` array. The [Configuration](./configuration.html) page shows the file it writes.

## Common mistakes

- **Running `erag:install-pwa` again after customizing.** Every publish uses `--force`, so it overwrites `config/pwa.php`, `sw.js`, `offline.html` and `logo.png`. To restore a single file, publish only its tag, for example `php artisan vendor:publish --tag=erag:publish-offline --force`.
- **A read-only `public/` folder.** `erag:update-manifest` stops with `❌ An error occurred while updating the manifest: Public directory is not writable. Check file permissions.` Give the user that runs Artisan write access to `public/`.
- **Cached config.** If you ran `php artisan config:cache`, changes to `config/pwa.php` are ignored until you cache again or run `php artisan config:clear`.

## Next steps

- Add the two directives to your layout: [Blade Directives](./directives.html).
- Change the name, colors and icon: [Configuration](./configuration.html).
- Using Livewire or Inertia: [Framework Integrations](./frameworks.html).

---
title: "Configuration Settings"
description: "Set the app name, colors, display mode, icons, install button, debug logging and Livewire option in config/pwa.php, then rebuild manifest.json."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/configuration.md
</div>

# Configuration

Everything the package does is driven by `config/pwa.php`, which `php artisan erag:install-pwa` publishes. Use this page when you want to rename the app, change its colors or icon, hide the install button, turn on console logging, or set up Livewire. If you have not published the file yet, start with [Installation](./installation.html).

## Main Options

Here is the default structure of `config/pwa.php`:

```php
return [
    // Show or hide the install prompt button globally on your site
    'install-button' => true,

    'manifest' => [
        'name' => 'Laravel PWA',
        'short_name' => 'LPT',
        'background_color' => '#6777ef',
        'display' => 'fullscreen',
        'description' => 'A Progressive Web Application setup for Laravel projects.',
        'theme_color' => '#6777ef',
        'icons' => [
            [
                'src' => 'logo.png',
                'sizes' => '512x512',
                'type' => 'image/png',
            ],
        ],
    ],

    // Toggle service worker logging in the browser console
    'debug' => env('APP_DEBUG', false),

    // Set to true if using Livewire to ensure smooth script loading
    'livewire-app' => false,
];
```

## Option Details

### `install-button`
When `true`, `@PwaHead` prints the button styles and `@RegisterServiceWorkerScript` prints the floating install button and its script. Set it to `false` to leave both out. The service worker is still registered either way. See [Install Prompt and Offline Support](./install-prompt.html).

### `manifest` array
Defines the standard web application manifest options. When you configure these settings, they compile directly into the output `manifest.json` file.

- **`name`**: The full name of your application displayed on the splash screen and app directories. `@PwaHead` also uses it for the `apple-mobile-web-app-title` meta tag.
- **`short_name`**: The name displayed on user home screens when space is limited.
- **`background_color`**: The background color of the splash screen shown when launching the PWA.
- **`theme_color`**: The toolbar/browser header theme color. `@PwaHead` prints it as `<meta name="theme-color">`.
- **`display`**: Display mode. Can be `fullscreen`, `standalone`, `minimal-ui`, or `browser`. We default to `fullscreen`.
- **`description`**: A short description of the app.

The command writes every key in this array to `manifest.json` as is, so you can add other manifest members (such as `orientation`) yourself. The package does not check them. `start_url` is the exception: it is always written as `/`, and any value you set is replaced.

### `icons`
A list of icons. Each `src` is a path relative to `public/`. The default `logo.png` means the file must exist at `public/logo.png`. The first icon in the list is also used by the directives for the `apple-touch-icon` link and the install button image. The [logo upload helper](./logo-upload.html) always saves to `public/logo.png`, so keep the first icon pointing there if you use it.

### `debug`
When `true`, the registration script logs `Service worker registration succeeded:` or `Service worker registration failed` to the browser console. When `false`, those lines are commented out. It follows `APP_DEBUG` by default.

### `livewire-app`
Adds `data-navigate-once` to the registration script. See [Framework Integrations](./frameworks.html).

If you think an option is missing here, see [Contributing](./contributing.html) for how to report it.

---

## Updating the Manifest File

Whenever you change properties inside the `manifest` array in `config/pwa.php`, you must regenerate the actual manifest file by running the Artisan update command:

```bash
php artisan erag:update-manifest
```

For example, with `'name' => 'Acme Field App'`, `'short_name' => 'Acme'`, `'display' => 'standalone'` and both colors set to `#111827`, the command prints `✅ Manifest JSON updated successfully.` and writes this `public/manifest.json`:

```json
{
    "name": "Acme Field App",
    "short_name": "Acme",
    "background_color": "#111827",
    "display": "standalone",
    "description": "A Progressive Web Application setup for Laravel projects.",
    "theme_color": "#111827",
    "start_url": "/",
    "icons": [
        {
            "src": "logo.png",
            "sizes": "512x512",
            "type": "image/png"
        }
    ]
}
```

`start_url` and `icons` are always placed last. To change manifest values at runtime instead, for example from an admin settings page, use the [PWA facade](./facade.html).

## Common mistakes

- **Editing the config and not running the command.** `manifest.json` is a static file. Browsers keep reading the old values until you run `erag:update-manifest`. The meta tags from `@PwaHead`, on the other hand, read the config on every request, so the two can drift apart.
- **An empty `icons` array.** The command stops with `⚠️  Manifest is missing icons. Operation aborted.` and leaves the old file in place.
- **An icon path that does not exist.** The command does not check files. Make sure every `src` is a real file under `public/`.
- **Config caching.** After `php artisan config:cache`, re-cache before running the command, or it reads the old values.

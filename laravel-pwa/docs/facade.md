---
title: "PWA Facade API Reference"
description: "Update webmanifest properties dynamically at runtime inside Laravel controllers, jobs, and middleware using the PWA Facade."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/facade.md
</div>

# Facade API

The `PWA` facade lets you rewrite `public/manifest.json` from PHP while the app is running. Use it when the app name, colors or display mode come from a settings screen or a database, for example in a multi-brand admin panel. If the values never change after deploy, edit `config/pwa.php` and run `php artisan erag:update-manifest` instead, as shown in [Configuration](./configuration.html).

## Basic Usage

Import the facade inside your controller, job, or service class:

```php
use EragLaravelPwa\Facades\PWA;

PWA::update([
    'name' => 'Laravel Apps',
    'short_name' => 'LA',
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
]);
```

The facade resolves `EragLaravelPwa\Services\PWAService`. The `pwa()` helper returns the same service, so `pwa()->update([...])` works too.

## How it works

1. `update()` takes the full manifest as an array and returns `true` on success or `false` on failure.
2. It removes any `start_url` you pass, adds `"start_url": "/"`, and moves `icons` to the end.
3. It deletes the old `public/manifest.json` and writes the new one.

`update()` does **not** merge with your config or the old file. Keys you leave out are missing from the new manifest. To change only a few values, start from the config:

```php
namespace App\Http\Controllers;

use EragLaravelPwa\Facades\PWA;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;

class PwaSettingsController extends Controller
{
    public function update(Request $request): RedirectResponse
    {
        $validated = $request->validate([
            'name' => ['required', 'string', 'max:60'],
            'short_name' => ['required', 'string', 'max:20'],
            'theme_color' => ['required', 'regex:/^#[0-9a-fA-F]{6}$/'],
        ]);

        $updated = PWA::update(array_merge(config('pwa.manifest'), $validated));

        return back()->with(
            $updated ? 'status' : 'error',
            $updated ? 'PWA manifest updated.' : 'PWA manifest update failed.'
        );
    }
}
```

After a successful call, `public/manifest.json` holds the config values with your three fields replaced, plus `"start_url": "/"`.

## Common mistakes

- **Leaving out `icons`.** The service reads the `icons` key directly. Without it the call fails and returns `false`.
- **Expecting an exception.** `update()` catches errors and returns `false`. If you want the exception, call `PWA::createOrUpdate($manifest)`, which throws a `RuntimeException` when the array cannot be encoded or `public/` is not writable.
- **Expecting the meta tags to change.** `@PwaHead` reads `theme_color`, `name` and the first icon from `config/pwa.php`, not from `manifest.json`. Store runtime values somewhere your config can read them if both must match.
- **Running `erag:update-manifest` later.** The command writes the config values and overwrites what the facade wrote.
- **Two classes named `PWA`.** The logo helper is `EragLaravelPwa\Core\PWA`, not the facade. If one file needs both, alias one: `use EragLaravelPwa\Core\PWA as PwaLogo;`. See [Dynamic Logo Uploads](./logo-upload.html).
- **Several servers or a fresh filesystem on each deploy.** The file is written to the local `public/` folder of the server that handled the request, so other servers and new deploys don't see it.

---

## Directory Permissions 🛡️

> [!IMPORTANT]
> Since the facade writes files directly at runtime, make sure your application's **`public/` folder is writable** by the web server process (e.g. `www-data` or `nginx`). If the folder is read-only, `update()` returns `false` and `createOrUpdate()` throws `Public directory is not writable. Check file permissions.`

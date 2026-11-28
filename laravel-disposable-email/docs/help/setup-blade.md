---
title: "Setup and Blade Help"
description: "Fix install, config publishing, service provider discovery, and @disposableEmail Blade conditional problems in Laravel Disposable Email."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/help/setup-blade.md
</div>

# Setup and Blade Help

Use this page when the package does not seem to load at all: the rule name is unknown, the facade class is missing, the commands are not listed, or the Blade conditional prints as text. Most of these come down to installation steps or Laravel caches.

## Check the installation

```bash
composer require erag/laravel-disposable-email
php artisan erag:install-disposable-email
```

The install command clears the package cache and publishes `config/disposable-email.php`. A successful run ends with:

```text
✅ Disposable Email Package Installed Successfully!
```

The install command publishes with `--force`, so running it again **overwrites** your edited config file. Copy your changes first. To publish the file only when it does not exist yet, use:

```bash
php artisan vendor:publish --tag=erag:publish-disposable-config
```

Run `php artisan list` and look for `erag:install-disposable-email`, `erag:sync-disposable-email-list`, and `disposable:stats`. If they are missing, the service provider is not loaded.

## When package discovery is off

If your `composer.json` lists the package under `extra.laravel.dont-discover`, register the provider yourself.

Laravel 11 and newer, in `bootstrap/providers.php`:

```php
return [
    App\Providers\AppServiceProvider::class,
    EragLaravelDisposableEmail\LaravelDisposableEmailServiceProvider::class,
];
```

Laravel 10, in the `providers` array of `config/app.php`. Add the alias in the `aliases` array if you want `use Disposable;`:

```php
'Disposable' => EragLaravelDisposableEmail\Facades\Disposable::class,
```

Then run `php artisan package:discover` to rebuild the package manifest.

## Error messages and fixes

| You see | Cause and fix |
| --- | --- |
| `Method Illuminate\Validation\Validator::validateDisposableEmail does not exist.` | The provider did not boot, so the `disposable_email` rule is not registered. Check discovery as above. |
| `Class "Disposable" not found` | The alias is missing. Import `EragLaravelDisposableEmail\Facades\Disposable` or add the alias. |
| `@disposableEmail(...)` shows as text in the page, or the view fails with `syntax error, unexpected token "else"` | The directive was not registered when the view compiled. Blade leaves unknown directives as text, and the `@else` inside them then has no opening `if`. Fix the provider, then run `php artisan view:clear`. |
| A `ViewException` saying the argument must be of type string | A `null` email reached `@disposableEmail`. Pass `$user->email ?? ''`. |
| Config changes do nothing | The config is cached. Run `php artisan config:clear`, or `php artisan config:cache` again. |

## Blade conditional reminders

Pass a full email or a bare domain to the [`@disposableEmail` conditional](../runtime/blade.html). It checks disposable status only. A malformed value renders the `@else` branch, and request validation is still responsible for accepting or rejecting input.

## Related pages

- [Blade Conditional](../runtime/blade.html)
- [Validation Help](./validation.html)
- [Sync and Cache Help](./sync-cache.html)

---
title: "Cache Configuration"
description: "Turn on caching for the disposable domain list in Laravel, pick a cache_ttl, and clear the cached list after you edit blacklist files by hand."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/advanced/cache.md
</div>

# Caching

Turn on caching once you have synced the remote list or added large custom files. Without it, every check reads and parses every `.txt` file in your `blacklist_file` directory. With it, the combined list is built once and kept in your Laravel cache until it expires.

## Enable it

```php
// config/disposable-email.php
'cache_enabled' => true,
'cache_ttl' => 3600,
```

`cache_ttl` is in seconds. The default is 60. Caching is off by default.

The package uses your application's default cache store, the one set in `config/cache.php`.

## What is cached

The combined map of bundled and custom domains, with the source of each, is stored under these keys:

```text
erag-unauthorized-email-provider-sources
erag-unauthorized-email-providers
```

These are not cached and are read from config on every check: `whitelist`, `block_subdomains`, and validation modes.

## How the TTL is used

On Laravel 11.24.0 and newer, the package uses `Cache::flexible()` with a fresh period of half the TTL and a stale period up to twice the TTL. After the fresh period, the old list can still be served while Laravel rebuilds it in the background. So with `cache_ttl` set to 3600, an old list can be served for up to two hours. On older Laravel versions it uses `Cache::remember()` with the TTL as is.

## Clearing it

The install command and the sync command clear both keys for you. The sync clears them after writing the new files, so a lookup during the sync cannot cache the old list again.

After you edit a custom `.txt` file by hand, clear the keys yourself:

```bash
php artisan cache:forget erag-unauthorized-email-provider-sources
php artisan cache:forget erag-unauthorized-email-providers
```

`php artisan cache:clear` also works, but it empties the whole default cache store.

## What you get back

`php artisan disposable:stats` shows `Cache enabled` as `yes` and your TTL. Checks return the same results as without caching. They just do not read the files each time.

## Common mistakes

- **Manual edits do not apply.** The cache is not cleared when you change a file by hand. Use the commands above.
- **The `array` store.** It only lasts for one request, so caching has almost no effect. Use a store that persists, such as `redis`, `database`, or `file`.
- **Large values.** With the full synced list, the cached map is large. Some stores limit value size, for example memcached's default 1 MB item limit, so check your store's limits.
- **Shared cache, separate files.** If several servers share one cache but each has its own `blacklist_file`, the cached list is whichever server built it last. Keep the files the same on every server.

## Related pages

- [Remote Sync](../domains/sync.html)
- [Custom Blacklist](../domains/blacklist.html)
- [Sync and Cache Help](../help/sync-cache.html)

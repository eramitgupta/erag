---
title: "Domain List Statistics"
description: "Inspect loaded disposable email domains, active remote blacklist sources, cache status, and package metrics using built-in Laravel tools."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/domains/stats.md
</div>

# Package Stats

Run `disposable:stats` when you want to see what the package has loaded on a given machine. It is the quickest way to confirm that a sync worked, that a custom blacklist file is being read, or that a server has the same settings as your local copy. The command only reads. It never changes files or the cache.

## Run it

```bash
php artisan disposable:stats
```

## What you get back

The command prints a two-column table. On a fresh install with the default config and no synced files, it looks like this (domain counts shortened):

```text
+--------------------------+-------+
| Metric                   | Value |
+--------------------------+-------+
| Built-in domains         | …     |
| Custom blacklist domains | 0     |
| Total domains            | …     |
| Whitelist domains        | 0     |
| Remote sources           | 1     |
| Cache enabled            | no    |
| Cache TTL                | 60    |
| Block subdomains         | yes   |
| Last synced              | never |
+--------------------------+-------+
```

What each row means:

| Row | Where it comes from |
| --- | --- |
| Built-in domains | The list bundled with the package, about 3,750 domains. |
| Custom blacklist domains | Unique valid domains in all `.txt` files in `blacklist_file`, including synced files. |
| Total domains | Built-in and custom combined, each domain counted once. It is usually less than the two rows added together. |
| Whitelist domains | Valid entries in the `whitelist` config. |
| Remote sources | The number of entries in `remote_url`. |
| Cache enabled, Cache TTL, Block subdomains | Your current config values. |
| Last synced | The newest change time of any `.txt` file in `blacklist_file`, or `never` when there are none. |

After syncing the maintained list, which holds 148,000+ domains (as of November 2026), the custom and total rows grow to match.

## Common mistakes

- **"Last synced" moved but you did not sync.** It reads file change times, so editing your own custom file also updates it.
- **Total does not match after an edit.** With `cache_enabled` on, the total comes from the cache while the custom row reads the files directly. If they disagree, clear the cache as shown on the [Caching](../advanced/cache.html) page.
- **Remote sources says 1 but the sync says no valid URLs.** This row counts entries, not valid URLs. The sync skips entries that are not valid URLs. Also, if `remote_url` is a single string instead of an array, this row shows `0` even though the sync accepts it.
- **Custom shows 0 on a server.** Check that `blacklist_file` points to the folder you expect, that the files end in `.txt`, and that the config cache is fresh (`php artisan config:cache`).

## Related pages

- [Custom Blacklist](./blacklist.html)
- [Remote Sync](./sync.html)
- [Caching](../advanced/cache.html)

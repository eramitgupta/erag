---
title: "Remote Blacklist Sync"
description: "Synchronize disposable domain blacklists from trusted remote GitHub repositories and URLs using Laravel artisan sync commands."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/domains/sync.md
</div>

# Remote Sync

The package ships with about 3,750 domains. The maintained remote list holds 148,000+ domains (as of November 2026) and changes often. Run the sync command to download that list, or any other list you trust, into your application storage so new throwaway services are blocked without a package update.

## Configure the sources

```php
// config/disposable-email.php
'remote_url' => [
    'https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt',
    'https://example.com/internal-disposable-domains.txt',
],

'sync_timeout' => 30,
```

`remote_url` takes an array of URLs. A single URL string also works. Entries that are not valid URLs are skipped. `sync_timeout` is the HTTP timeout in seconds. If it is not a positive number, 30 is used.

## Run it

```bash
php artisan erag:sync-disposable-email-list
```

For each URL the command:

1. Downloads the file, making up to two attempts.
2. Rejects the response if the request failed, the body is an HTML or XML page, or it contains no valid domains. Your existing file is not touched in that case.
3. Reads the body as JSON (nested arrays are flattened) or as one domain per line, and normalizes each entry.
4. Adds only the domains that are not already in the local file, keeping the existing lines exactly as they are.
5. Writes the result to a temporary file and renames it over the old one, under a lock, so readers never see half a file and two syncs cannot overwrite each other.

The file name comes from the URL: the default source is saved as `disposable_email.txt` in your `blacklist_file` directory. After all URLs are done, the command clears the package cache.

## What you get back

A first run prints something like this:

```text
Fetching: https://raw.githubusercontent.com/eramitgupta/disposable-email/main/disposable_email.txt
Added {count} new domains to /var/www/app/storage/app/blacklist_file/disposable_email.txt

Sync complete. Synced: 1. Failed: 0.
```

When nothing changed:

```text
No new domains found in [https://raw.githubusercontent.com/...]. /var/www/app/storage/app/blacklist_file/disposable_email.txt is already up to date.
```

The command exits with code 0 when at least one source synced, and 1 when none did.

## Common mistakes

- **Expecting removed domains to go away.** The sync only adds. A domain removed upstream stays in your file. To start clean, delete the synced file and run the command again.
- **Using a GitHub page URL.** A `github.com/.../blob/...` link returns an HTML page and fails with "Received an HTML/XML page instead of a domain list". Use the `raw.githubusercontent.com` URL.
- **Two sources with the same file name.** URLs that end in the same file name write into the same local file. Rename one of them if you want them kept apart.
- **Several servers.** Each server reads its own `blacklist_file` directory. Run the sync on every server, or use shared storage.
- **Timeouts behind a firewall.** Raise `sync_timeout` or allow outbound HTTPS to the source host.
- **Expecting the bundled list to change.** The command writes to application storage only. The package's bundled list is not modified.

## Related pages

- [Schedule Sync](../advanced/schedule.html)
- [Custom Blacklist](./blacklist.html)
- [Sync and Cache Help](../help/sync-cache.html)

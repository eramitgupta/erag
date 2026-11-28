---
title: "Sync and Cache Troubleshooting"
description: "Resolve common issues with remote blacklist downloads, scheduled sync timeouts, file permissions, and cache invalidation in Laravel."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/help/sync-cache.md
</div>

# Sync and Cache Help

Use this page when `php artisan erag:sync-disposable-email-list` fails, or when a domain you added or synced is still not blocked. The sync command prints one line per problem, and the messages below come straight from it.

## Read the summary line first

Every run that gets as far as downloading ends with a line like this:

```text
Sync complete. Synced: 1. Failed: 0.
```

The command exits with code 0 when at least one source synced, and 1 when none did. A failed source never changes your existing file, so the last good list keeps working.

## Sync messages and fixes

| Message | What to do |
| --- | --- |
| `Invalid disposable-email.blacklist_file config value.` | `blacklist_file` is empty or not a string. Set it to a directory path, such as `storage_path('app/blacklist_file')`. |
| `No valid remote URLs configured in disposable-email.remote_url.` | `remote_url` is empty or holds no valid URLs. Add full `https://` URLs. |
| `Unable to create blacklist directory [...]` | The app user cannot create the folder. Create it yourself or fix the permissions of its parent. |
| `Request failed for [url]: ...` | The request timed out, could not connect, or returned an error status after two attempts. Check network access from the server and raise `sync_timeout` if the source is slow. |
| `Failed to fetch [url]. HTTP status: ...` | The source answered with an error status. Check the URL in a browser. |
| `Received an HTML/XML page instead of a domain list from [url].` | The URL points to a web page, such as a GitHub `blob` link or a login page. Use the raw file URL. |
| `No valid domains found in [url]. Skipping write.` | The body had no usable domains. Check that the file has one domain per line or is a JSON array of domains. |
| `Unable to write [path]: Another sync is currently updating this list.` | Another sync held the lock for the whole wait. Let it finish, and use `withoutOverlapping()` when [scheduling](../advanced/schedule.html). |
| `Unable to write [path]: The existing list is not a readable file.` | Something at that path is a folder or cannot be read. Fix it, since the command refuses to replace it. |
| `Unable to write [path]: Unable to write the temporary file.` or `Unable to replace the existing list.` | The disk is full or the folder is not writable by the app user. |

## A domain is still not blocked

1. Run `php artisan disposable:stats`. If **Custom blacklist domains** is 0, the files are not being read. Check `blacklist_file` and that each file ends in `.txt`.
2. Run `Disposable::check('user@the-domain.test')->toArray()` in Tinker. A `source` of `whitelist` means the whitelist wins.
3. If `cache_enabled` is on and you edited a file by hand, clear the cache:

```bash
php artisan cache:forget erag-unauthorized-email-provider-sources
php artisan cache:forget erag-unauthorized-email-providers
```

4. If you use `php artisan config:cache`, run it again after config changes.

## Common mistakes

- **Expecting the sync to remove domains.** It only adds. Delete the synced file and sync again for a fresh copy.
- **Manual edits to a synced file.** They are kept, because the sync appends without rewriting existing lines. A separate `custom.txt` is still easier to manage.
- **Different results on each server.** Each server reads its own folder. Sync on all of them.

## Related pages

- [Remote Sync](../domains/sync.html)
- [Caching](../advanced/cache.html)
- [Validation Help](./validation.html)

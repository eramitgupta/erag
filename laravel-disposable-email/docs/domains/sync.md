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

Configure one or more URLs in `remote_url`, then run:

```bash
php artisan erag:sync-disposable-email-list
```

The command clears package caches, fetches each source, normalizes JSON or newline text, and writes sorted unique domains to `blacklist_file`, next to your [custom blacklist](./blacklist.html) files.

Use `sync_timeout` to control the HTTP timeout. A source failure is reported without hiding successful sources. If a sync keeps failing, see [Sync and Cache Help](../help/sync-cache.html).

This command updates application storage, not the package's built-in source array.

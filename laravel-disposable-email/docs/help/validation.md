---
title: "Validation Troubleshooting"
description: "Diagnose and fix false positive rejections, DNS MX lookup timeouts, and custom validation rule errors in Laravel Disposable Email."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/help/validation.md
</div>


# Validation Help

If a disposable address passes:

- Confirm the rule is exactly `disposable_email`.
- Check the domain in built-in/custom lists and the whitelist.
- Clear cache and sync remote sources again.
- Use `Disposable::check($email)->toArray()` to inspect the match source.

If RFC/DNS validation fails, verify the selected mode, network DNS access, and PHP `intl` for `dns` or `spoof`.

If syncing or clearing the cache does not help, see [Sync and Cache Help](./sync-cache.html). Other common problems are listed on the [troubleshooting](../troubleshooting.html) page.

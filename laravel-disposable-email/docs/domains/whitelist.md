---
title: "Domain Whitelisting"
description: "Safelist trusted domains like Gmail, Outlook, and corporate emails so they are never falsely rejected by disposable validation filters."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/domains/whitelist.md
</div>

# Whitelist

Use the whitelist when a domain you trust appears on a disposable list. That can happen with shared or new mail providers, or with a test inbox service your QA team uses on staging. A whitelisted domain always passes the disposable check.

## Add domains

```php
// config/disposable-email.php
'whitelist' => [
    'trusted-test-domain.com',
    'qa@another-trusted.test',
],
```

Each entry is trimmed and lowercased. If it contains `@`, only the domain part is used, so `qa@another-trusted.test` whitelists `another-trusted.test`. Entries that are not plain domains, such as `*.example.com` or `localhost`, are skipped without an error.

## Different lists per environment

The whitelist is a normal config array, so you can fill it from your own environment variable:

```php
'whitelist' => array_filter(explode(',', (string) env('DISPOSABLE_EMAIL_WHITELIST', ''))),
```

```dotenv
DISPOSABLE_EMAIL_WHITELIST=mailinator.com,trusted-test-domain.com
```

`DISPOSABLE_EMAIL_WHITELIST` is a name you choose. The package does not read it on its own.

## How precedence works

The whitelist is checked before any block list: the bundled list, your custom `.txt` files, synced files, and a custom list passed to `DisposableEmailRule`. It does not skip format checks. With `disposable_email:filter`, `user..name@example.com` still fails even when `example.com` is whitelisted.

The whitelist is read from config on every check. It is not stored in the package cache, so changes apply right away.

## What you get back

With `mailinator.com` in the whitelist:

```php
use EragLaravelDisposableEmail\Facades\Disposable;

Disposable::email('john@mailinator.com');                 // false
Disposable::check('john@mailinator.com')->whitelisted();  // true

Disposable::check('a@mail.mailinator.com')->toArray();
// ['disposable' => false, 'domain' => 'mail.mailinator.com', 'matched_domain' => 'mailinator.com', 'source' => 'whitelist']
```

Validation with `disposable_email` passes for these addresses.

## Common mistakes

- **Whitelisting more than you meant.** With `block_subdomains` on, a whitelisted parent also allows all of its subdomains. See [Subdomain Blocking](./subdomains.html).
- **Expecting it to skip other rules.** Laravel's `email` rule and the package's RFC, DNS, spoof, and filter modes still run.
- **The change does not show on the server.** If the app uses `php artisan config:cache`, run it again after editing the config or the environment variable.
- **A typo in the domain.** Run `php artisan disposable:stats` and check the **Whitelist domains** row, or call `Disposable::check()` and look for `source` `whitelist`.

## Related pages

- [Subdomain Blocking](./subdomains.html)
- [Custom Blacklist](./blacklist.html)
- [Package Stats](./stats.html)

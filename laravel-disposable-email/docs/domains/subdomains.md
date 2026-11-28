---
title: "Subdomain Blocking"
description: "Configure recursive subdomain matching in Laravel Disposable Email to automatically block disposable subdomains from flagged parent domains."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/domains/subdomains.md
</div>

# Subdomain Blocking

Many disposable services hand out addresses on endless subdomains, such as `anything.mailinator.com`. Listing every one is not possible, so the package can match a listed parent domain instead. This page explains how that works and when you might turn it off.

## The setting

Subdomain blocking is on by default:

```php
// config/disposable-email.php
'block_subdomains' => true,
```

## How matching works

The package first looks for the exact domain. If there is no exact match and `block_subdomains` is `true`, it removes the leftmost part of the domain and tries again, until only two parts are left.

For `user@a.b.mailinator.com` it checks, in order:

1. `a.b.mailinator.com`
2. `b.mailinator.com`
3. `mailinator.com`

It works upward only. Listing `mail.example.test` does not block `example.test`.

The same matching is used for the bundled list, your custom blacklist files, a custom list passed to `DisposableEmailRule`, and the whitelist.

## What you get back

With the default setting:

```php
use EragLaravelDisposableEmail\Facades\Disposable;

Disposable::check('user@mail.mailinator.com')->toArray();
// ['disposable' => true, 'domain' => 'mail.mailinator.com', 'matched_domain' => 'mailinator.com', 'source' => 'built-in']
```

With `'block_subdomains' => false`, the same call returns `disposable` `false`, because `mail.mailinator.com` itself is not listed. `john@mailinator.com` still fails, because exact matches always count.

The setting is read on every check and is not part of the cached list, so a change applies right away. If you use `php artisan config:cache`, run it again after editing the config file.

## Changing it in tests

```php
config()->set('disposable-email.block_subdomains', false);

expect(Disposable::email('user@mail.mailinator.com'))->toBeFalse();
```

## Common mistakes

- **Turning it off to fix one false positive.** That lets every subdomain of every listed domain through. Add the one subdomain you trust to the [whitelist](./whitelist.html) instead. The whitelist is checked first and an exact whitelist entry wins.
- **Whitelisting a parent domain by accident.** With the setting on, whitelisting `example.test` also allows `anything.example.test`. Whitelist the exact subdomain if that is all you need.
- **Writing wildcard entries.** `*.example.test` is not supported and is skipped when files are read. List `example.test` and keep this setting on.
- **Reading `domain()` as the listed entry.** For a subdomain match, `domain()` is the full checked domain and `matchedDomain()` is the parent that matched. See [Detailed Result](../runtime/result.html).

## Related pages

- [Whitelist](./whitelist.html)
- [Custom Blacklist](./blacklist.html)
- [Detailed Result](../runtime/result.html)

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

Use this page when validation does something you did not expect: a disposable address gets through, a real address is rejected, the message is not the one you expected, or validation throws an exception instead of returning an error.

## Start with the detailed result

Before changing anything, ask the package why it made its decision:

```php
use EragLaravelDisposableEmail\Facades\Disposable;

Disposable::check('john@example-temp.test')->toArray();
// ['disposable' => false, 'domain' => 'example-temp.test', 'matched_domain' => null, 'source' => null]
```

`source` tells you which list matched: `built-in`, `custom`, `whitelist`, or `null` for none. See [Detailed Result](../runtime/result.html).

## A disposable address passes

- **The domain is on no list.** `source` is `null`. Add it to a [custom blacklist file](../domains/blacklist.html) or run the [sync command](../domains/sync.html).
- **The domain is whitelisted.** `source` is `whitelist`. Remove it from the `whitelist` config.
- **The field was empty.** Laravel skips `disposable_email` for empty values. Add `required`.
- **A custom list replaced the defaults.** `new DisposableEmailRule(['a.test'])` checks only `a.test`. Use `new DisposableEmailRule()` for the package lists.
- **`block_subdomains` is off.** `mail.mailinator.com` then passes even though `mailinator.com` is listed.
- **The cache is stale.** With `cache_enabled` on, clear the cache after manual file edits. See [Sync and Cache Help](./sync-cache.html).
- **A different route skips the rule.** Check that the update or API request uses the rule too, not only the signup form.

## A real address is rejected

Look at `matched_domain`. If it is a parent of the user's domain, subdomain blocking matched it. Add the exact domain to the [whitelist](../domains/whitelist.html). If you think a domain is listed by mistake, report it in the [blocklist repository](https://github.com/eramitgupta/disposable-email).

## The message is not what you expected

The string rule `disposable_email` always shows "The :attribute belongs to an unauthorized email provider.", even when the value has no `@` or a mode failed. The rule object shows a specific message for each case. See [Rule Object](../validation/rule-object.html).

## Exceptions instead of errors

| Exception | Cause |
| --- | --- |
| `InvalidArgumentException: Unsupported disposable email validation mode [...]` | A mode name is wrong. See [RFC / DNS Validation](../advanced/rfc-dns.html). |
| `BadMethodCallException: Method ...::validateDisposableEmail does not exist.` | The service provider is not loaded. See [Setup and Blade Help](./setup-blade.html). |
| `ErrorException: Array to string conversion` | The input was an array. Put `bail` and `string` before the rule. |
| `TypeError` from `Disposable::email()` | A `null` was passed. Use `?? ''`. |

## DNS mode fails in tests

The `dns` mode makes real DNS lookups and needs PHP `intl`. Turn it on only in production, for example with `app()->isProduction()`.

## Test your own setup

```php
it('rejects disposable addresses at signup', function () {
    $this->post('/register', [
        'name' => 'John',
        'email' => 'john@mailinator.com',
        'password' => 'password',
        'password_confirmation' => 'password',
    ])->assertSessionHasErrors([
        'email' => 'The email belongs to an unauthorized email provider.',
    ]);
});
```

## Related pages

- [Sync and Cache Help](./sync-cache.html)
- [Detailed Result](../runtime/result.html)
- [Whitelist](../domains/whitelist.html)
- [Contributing guide](../maintainers/contributing.html), if you found a bug these pages don't cover

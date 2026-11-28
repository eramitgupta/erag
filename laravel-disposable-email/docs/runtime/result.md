---
title: "Inspection and Result Object"
description: "Use Disposable::check() to get a result object with the checked domain, the matched list entry, its source list, and the whitelist flag."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/runtime/result.md
</div>

# Detailed Result

`Disposable::check()` returns a result object instead of a boolean. Use it when you need to know why an address was flagged: which domain matched and which list it came from. That is useful in logs, admin screens, support tools, and API debugging, and when you want to treat bundled and custom matches differently.

## The result object

```php
use EragLaravelDisposableEmail\Facades\Disposable;

$result = Disposable::check('user@mail.mailinator.com');

$result->disposable();    // true
$result->domain();        // 'mail.mailinator.com', the domain that was checked
$result->matchedDomain(); // 'mailinator.com', the list entry that matched
$result->source();        // 'built-in'
$result->whitelisted();   // false
$result->toArray();
```

The object is an instance of `EragLaravelDisposableEmail\Support\DisposableEmailResult`. `check()` also exists as a static call: `DisposableEmailRule::check()`.

`check()` runs the same lookup as `Disposable::email()`. In fact, `email()` and `domain()` just return `check()->disposable()`. So you can switch from the boolean methods to `check()` at any time without changing results. You only gain the extra details.

## What `source()` can return

| Value | Meaning |
| --- | --- |
| `built-in` | Matched the list bundled with the package (about 3,750 domains). |
| `custom` | Matched a `.txt` file in your `blacklist_file` directory. Domains added by the sync command are also reported as `custom`, because the sync writes into that directory. |
| `whitelist` | Matched your `whitelist` config. `disposable()` is `false`. |
| `null` | No list matched. |

## Example output

These are the `toArray()` results for a few inputs, with `abakiss.com` in a custom blacklist file:

```php
Disposable::check('test@mailinator.com')->toArray();
// ['disposable' => true, 'domain' => 'mailinator.com', 'matched_domain' => 'mailinator.com', 'source' => 'built-in']

Disposable::check('person@abakiss.com')->toArray();
// ['disposable' => true, 'domain' => 'abakiss.com', 'matched_domain' => 'abakiss.com', 'source' => 'custom']

Disposable::check('person@gmail.com')->toArray();
// ['disposable' => false, 'domain' => 'gmail.com', 'matched_domain' => null, 'source' => null]

Disposable::check('')->toArray();
// ['disposable' => false, 'domain' => '', 'matched_domain' => null, 'source' => null]
```

With `mailinator.com` in the whitelist, `Disposable::check('a@mail.mailinator.com')` returns `disposable` `false`, `matched_domain` `mailinator.com`, and `source` `whitelist`.

## Full example: log the reason

```php
use EragLaravelDisposableEmail\Facades\Disposable;
use Illuminate\Support\Facades\Log;

$result = Disposable::check($request->input('email', ''));

if ($result->disposable()) {
    Log::notice('Disposable signup blocked', $result->toArray());
}
```

## Common mistakes

- **Comparing `source()` with `remote` or `synced`.** Those values do not exist. Synced domains report `custom`.
- **Using `domain()` when you mean the list entry.** For subdomain matches they differ. `domain()` is what was checked and `matchedDomain()` is the listed parent. See [Subdomain Blocking](../domains/subdomains.html).
- **Treating a set `matchedDomain()` as disposable.** A whitelist match also sets it. Check `disposable()` or `whitelisted()`.
- **Expecting the result to reflect a rule's custom list or modes.** `check()` always uses the package lists and never runs RFC or DNS checks.

## Related pages

- [Runtime Checks](./checks.html)
- [Whitelist](../domains/whitelist.html)
- [Validation Help](../help/validation.html)

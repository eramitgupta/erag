---
title: "Runtime Email Checks"
description: "Perform real-time disposable email checks in Laravel controllers, jobs, and API endpoints using the Disposable facade or helper methods."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/runtime/checks.md
</div>

# Runtime Checks

Use the `Disposable` facade when you need a plain `true` or `false` outside request validation. Typical cases are flagging a signup for review instead of blocking it, checking addresses in a queued job or listener, and scanning the users you already have.

## The methods

```php
use EragLaravelDisposableEmail\Facades\Disposable;

Disposable::email('john@mailinator.com');       // true, bundled list
Disposable::email('john@mail.mailinator.com');  // true, parent domain is listed
Disposable::domain('mailinator.com');           // true
Disposable::domain('john@mailinator.com');      // true, the domain is taken from the email
Disposable::email('john@gmail.com');            // false
Disposable::email('not-an-email');              // false
Disposable::email('');                          // false
```

`email()` and `domain()` run the same check. Both accept a full address or a bare domain, so `Disposable::email('mailinator.com')` also returns `true`. The same methods exist as static calls on the rule class: `DisposableEmailRule::email()` and `DisposableEmailRule::domain()`.

The short `use Disposable;` import works too, because package discovery registers that alias.

## How the check works

The value is trimmed and lowercased, and the part after `@` is taken as the domain. The package then looks at the `whitelist` config first. A whitelist match returns `false` straight away. Next it looks at the bundled list and every `.txt` file in your `blacklist_file` directory, which includes files written by the sync command. If there is no exact match and `block_subdomains` is on, parent domains are tried too. The answer is `true` only when a block list matched.

## Full example: flag instead of block

This newsletter endpoint accepts every valid address but marks disposable ones for review:

```php
<?php

namespace App\Http\Controllers;

use App\Models\Subscriber;
use EragLaravelDisposableEmail\Facades\Disposable;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;

class NewsletterController extends Controller
{
    public function store(Request $request): JsonResponse
    {
        $validated = $request->validate([
            'email' => ['required', 'string', 'email'],
        ]);

        $subscriber = Subscriber::create([
            'email' => $validated['email'],
            'needs_review' => Disposable::email($validated['email']),
        ]);

        return response()->json($subscriber, 201);
    }
}
```

## Scanning existing users

```php
use App\Models\User;
use EragLaravelDisposableEmail\Facades\Disposable;

User::query()->select(['id', 'email'])->chunkById(500, function ($users) {
    foreach ($users as $user) {
        if (Disposable::email($user->email ?? '')) {
            logger()->info('Disposable address found', ['user_id' => $user->id]);
        }
    }
});
```

## Common mistakes

- **Reading `false` as "valid email".** `false` only means the domain is not on a list. `not-an-email` returns `false`. Validate the format with Laravel's `email` rule first.
- **Expecting RFC or DNS checks.** These methods never use validation modes and never make DNS requests. Use the [RFC / DNS modes](../advanced/rfc-dns.html) in a validator for that.
- **Passing `null`.** The methods take a string, so `null` throws a `TypeError`. Use `$user->email ?? ''`.
- **Whitelisted domains return `false`.** That is by design. Use the [detailed result](./result.html) to see whether a `false` came from the whitelist.
- **Slow loops.** Without caching, each call reads every `.txt` file in `blacklist_file`. Turn on [caching](../advanced/cache.html) before scanning many records.
- **Old code calls `DisposableEmail::isDisposable()`.** That facade and method were removed in 5.x. See [Upgrade to 5.x](../upgrades/v5.html).

## Related pages

- [Detailed Result](./result.html)
- [Blade Conditional](./blade.html)
- [Caching](../advanced/cache.html)

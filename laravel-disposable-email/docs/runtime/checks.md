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

Use the `Disposable` facade when you need a boolean outside request validation:

```php
use Disposable;

Disposable::email('test@tempmail.com'); // true
Disposable::domain('tempmail.com');     // true
Disposable::domain('test@tempmail.com');
```

These methods check disposable-domain status. They do not perform RFC or DNS requests.

The namespaced facade is also available:

```php
use EragLaravelDisposableEmail\Facades\Disposable;
```

For match details, use the [detailed result](./result.html). To branch inside a view instead, use the [Blade conditional](./blade.html).

If your code still calls `DisposableEmail::isDisposable()`, see [Upgrade to 5.x](../upgrades/v5.html).

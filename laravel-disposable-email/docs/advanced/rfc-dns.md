---
title: "RFC and DNS Email Checks"
description: "Combine disposable email validation with strict RFC compliance, active DNS MX record verification, and domain spoofing prevention in Laravel."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/advanced/rfc-dns.md
</div>

# RFC / DNS Validation

Use validation modes when you want one rule to check both the address format and the disposable lists. The modes are Laravel's own `email` validators, passed through by the package, so `disposable_email:rfc,dns` runs the same checks as `email:rfc,dns` and then the disposable lookup.

## Pass modes to the string rule

```php
'email' => ['required', 'disposable_email:rfc'];
'email' => ['required', 'disposable_email:dns'];
'email' => ['required', 'disposable_email:rfc,dns'];
```

Available modes:

| Mode | Check |
| --- | --- |
| `rfc` | Validate against supported email RFCs |
| `strict` | Fail on RFC warnings |
| `dns` | Require a valid MX record |
| `spoof` | Reject deceptive Unicode addresses |
| `filter` | Use PHP `filter_var` validation |
| `filter_unicode` | Use Unicode-aware `filter_var` validation |

Any supported modes may be comma-separated:

```php
'email' => ['required', 'disposable_email:rfc,dns,spoof'];
```

Mode names are not case-sensitive, and a mode listed twice runs once.

## Pass modes to the rule object

```php
use EragLaravelDisposableEmail\Facades\Disposable;
use EragLaravelDisposableEmail\Rules\DisposableEmailRule;

'email' => ['required', Disposable::rule('rfc', 'dns')];
'email' => ['required', DisposableEmailRule::rule('rfc', 'dns')];
'email' => ['required', new DisposableEmailRule(modes: ['rfc', 'dns'])];
```

## Full example

```php
<?php

namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;

class SignupRequest extends FormRequest
{
    public function authorize(): bool
    {
        return true;
    }

    /**
     * @return array<string, array<int, string>>
     */
    public function rules(): array
    {
        $mode = app()->isProduction() ? 'disposable_email:rfc,dns' : 'disposable_email:rfc';

        return [
            'email' => ['bail', 'required', 'string', $mode],
        ];
    }
}
```

## Order of checks

1. The value must contain `@`.
2. The selected modes run.
3. The whitelist is checked. A match passes.
4. The disposable lists are checked.

So a whitelisted domain still has to pass the format and DNS checks.

## What you get back

For `user..name@example.com` with the `filter` mode:

- The string rule `disposable_email:filter` shows "The email belongs to an unauthorized email provider." The string rule always uses this one message.
- The rule object `Disposable::rule('filter')` shows Laravel's `validation.email` line, by default "The email field must be a valid email address."

Plain `disposable_email`, with no modes, passes that same address, because it only checks the domain.

## Common mistakes

- **DNS checks in tests or offline.** `dns` makes real DNS lookups, so tests can fail without network access. Use it only in production, as in the example.
- **Missing `intl`.** Laravel's `dns` and `spoof` validators require PHP's `intl` extension.
- **An unknown mode.** `disposable_email:mx` throws `InvalidArgumentException: Unsupported disposable email validation mode [mx].`
- **Modes in the wrong argument.** `new DisposableEmailRule(['rfc'])` blocks a domain called `rfc`. Use `modes:`.
- **Checking twice.** `email:rfc` plus `disposable_email:rfc` runs the RFC check twice. Pick one place.

## Related pages

- [Rule Object](../validation/rule-object.html)
- [Basic Validation](../validation/basic.html)
- [Validation Help](../help/validation.html)

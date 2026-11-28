---
title: "Class Validation Rule"
description: "Use the new Disposable validation rule object in Laravel validator arrays for type safety, autocomplete, and strict domain checking."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/validation/rule-object.md
</div>

# Rule Object

Use the rule class instead of the `disposable_email` string when you prefer class references in your rules array, when you want validation modes without building a rule string, or when you want to block a short list of your own domains instead of the package lists.

## Ways to create the rule

All of these return an `EragLaravelDisposableEmail\Rules\DisposableEmailRule` instance:

```php
use EragLaravelDisposableEmail\Facades\Disposable;
use EragLaravelDisposableEmail\Rules\DisposableEmailRule;

new DisposableEmailRule();                        // package lists, no modes
new DisposableEmailRule(modes: ['rfc', 'dns']);   // package lists plus modes
DisposableEmailRule::rule('rfc', 'dns');          // same as the line above
DisposableEmailRule::make('rfc');                 // alias of rule()
Disposable::rule('filter');                       // facade, same result
Disposable::make();                               // facade alias of rule()
```

The `Disposable` alias is registered by package discovery, so `use Disposable;` also works.

## Full example

```php
<?php

namespace App\Http\Requests;

use EragLaravelDisposableEmail\Facades\Disposable;
use Illuminate\Foundation\Http\FormRequest;

class InviteMemberRequest extends FormRequest
{
    public function authorize(): bool
    {
        return true;
    }

    /**
     * @return array<string, array<int, mixed>>
     */
    public function rules(): array
    {
        return [
            'email' => ['bail', 'required', 'string', Disposable::rule('rfc')],
        ];
    }
}
```

## Using your own domain list

Pass an array as the first argument to check only those domains:

```php
use EragLaravelDisposableEmail\Rules\DisposableEmailRule;

'email' => ['required', 'email', new DisposableEmailRule(['competitor.test', 'old-brand.test'])],
```

This list replaces the bundled and synced lists for that rule. `john@mailinator.com` passes it. The `whitelist` and `block_subdomains` settings still apply, so `john@mail.competitor.test` fails.

## What you get back

The rule object reports a more specific message than the string rule:

| Input | Message |
| --- | --- |
| `john@mailinator.com` | The email belongs to an unauthorized email provider. |
| `no-at-sign` | The email must contain an "@" symbol. |
| `user..name@example.com` with the `filter` mode | Laravel's `validation.email` line, by default "The email field must be a valid email address." |

The string rule `disposable_email` always shows the first message, whatever the reason.

The rule passes its messages through `__()`, so you can change them with a JSON translation file such as `lang/en.json`:

```json
{
    "The :attribute belongs to an unauthorized email provider.": "Please use a permanent email address."
}
```

## Common mistakes

- **Passing modes as the first argument.** `new DisposableEmailRule(['rfc'])` does not turn on RFC checks. It blocks a domain called `rfc` and nothing else. Use `modes: ['rfc']` or `DisposableEmailRule::rule('rfc')`.
- **Expecting a custom list to add to the package lists.** It replaces them for that rule. To add domains everywhere, use a [custom blacklist file](../domains/blacklist.html).
- **An unknown mode.** `Disposable::rule('mx')` throws `InvalidArgumentException: Unsupported disposable email validation mode [mx].` as soon as the rule is created. Modes are not case-sensitive, and repeats are ignored.
- **`Class "Disposable" not found`.** Package discovery is off. Import `EragLaravelDisposableEmail\Facades\Disposable` directly, or see [Setup and Blade Help](../help/setup-blade.html).

## Related pages

- [Basic Validation](./basic.html)
- [RFC / DNS Validation](../advanced/rfc-dns.html)
- [Custom Blacklist](../domains/blacklist.html)

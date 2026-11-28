---
title: "Form Request Validation"
description: "Implement disposable email verification inside Laravel Form Request classes with custom validation messages and authorization rules."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/validation/form-request.md
</div>

# Form Request Validation

Use a Form Request when the same rules are shared by more than one route, or when you want custom messages and attribute names to live next to the rules instead of inside the controller. The package rule works in a Form Request exactly like it does in `$request->validate()`.

## Create the request

```bash
php artisan make:request RegisterUserRequest
```

```php
<?php

namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;

class RegisterUserRequest extends FormRequest
{
    public function authorize(): bool
    {
        return true;
    }

    protected function prepareForValidation(): void
    {
        if (is_string($this->input('email'))) {
            $this->merge([
                'email' => strtolower(trim($this->input('email'))),
            ]);
        }
    }

    /**
     * @return array<string, array<int, string>>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:255'],
            'email' => ['bail', 'required', 'string', 'email', 'disposable_email', 'unique:users,email'],
            'password' => ['required', 'confirmed', 'min:8'],
        ];
    }

    /**
     * @return array<string, string>
     */
    public function messages(): array
    {
        return [
            'email.disposable_email' => 'Please sign up with a permanent email address.',
        ];
    }
}
```

Type-hint the request in your controller. Laravel validates it before the method runs:

```php
use App\Http\Requests\RegisterUserRequest;
use App\Models\User;
use Illuminate\Http\RedirectResponse;

public function store(RegisterUserRequest $request): RedirectResponse
{
    User::create($request->validated());

    return redirect('/dashboard');
}
```

## What you get back

For a normal form post, Laravel redirects back with the errors in the session. For a request that sends `Accept: application/json`, it returns status 422. Without the `messages()` method above, the body looks like this:

```json
{
    "message": "The email belongs to an unauthorized email provider.",
    "errors": {
        "email": [
            "The email belongs to an unauthorized email provider."
        ]
    }
}
```

With the `messages()` method, both places show your custom text instead. You can also rename the field in the message with an `attributes()` method, for example `'email' => 'email address'`, which gives "The email address belongs to an unauthorized email provider."

## Common mistakes

- **`authorize()` returns `false`.** The stub created by `make:request` returns `false`, so every request gets a 403 before validation runs. Return `true` or add your real check.
- **The message key does not match.** The key must be `field.rule`, so `email.disposable_email`. Keys like `email.disposable` are ignored and the default message is shown.
- **The message key does not reach a rule object.** `email.disposable_email` only applies to the string rule. If you use `Disposable::rule()` in the rules array, change its text through a JSON translation instead, as shown on the [Rule Object](./rule-object.html) page.
- **Saving the raw input.** The rule lowercases and trims the value only for its own check. It does not change what you save. Normalize the value in `prepareForValidation()`, as above, if you want stored emails to match what was checked.
- **Using `$request->all()`.** Use `$request->validated()` so only checked fields reach the database.

## Related pages

- [Basic Validation](./basic.html)
- [Rule Object](./rule-object.html)
- [Manual and API Validation](./manual-api.html)
- [RFC / DNS Validation](../advanced/rfc-dns.html)

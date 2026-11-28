---
title: "Basic Form Validation"
description: "Add the disposable_email rule to Laravel controller validation, read its error message, and customize it per form or for the whole app."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/validation/basic.md
</div>

# Basic Validation

Use the `disposable_email` rule when you want a form or controller to reject addresses from throwaway inboxes. It is the shortest way to use the package: add the rule name to the field's rules and Laravel does the rest. Most registration, contact, and newsletter forms only need this page.

## Add the rule to a controller

```php
<?php

namespace App\Http\Controllers;

use App\Models\User;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Hash;

class RegisterController extends Controller
{
    public function store(Request $request): RedirectResponse
    {
        $validated = $request->validate([
            'name' => ['required', 'string', 'max:255'],
            'email' => ['bail', 'required', 'email', 'disposable_email', 'unique:users,email'],
            'password' => ['required', 'confirmed', 'min:8'],
        ]);

        User::create([
            'name' => $validated['name'],
            'email' => $validated['email'],
            'password' => Hash::make($validated['password']),
        ]);

        return redirect('/dashboard');
    }
}
```

The pipe-separated string form works the same way:

```php
'email' => 'bail|required|email|disposable_email',
```

Show the error next to the field in your Blade form:

```blade
<input type="email" name="email" value="{{ old('email') }}">

@error('email')
    <p>{{ $message }}</p>
@enderror
```

## What you get back

When someone submits `john@mailinator.com`, validation fails and the `email` field gets this message:

```text
The email belongs to an unauthorized email provider.
```

The text comes from the package's service provider, not from a language file. To change it for one form, pass a custom message:

```php
$request->validate([
    'email' => ['required', 'email', 'disposable_email'],
], [
    'email.disposable_email' => 'Please use a permanent email address.',
]);
```

To change it everywhere, add a `disposable_email` line to `lang/en/validation.php` (run `php artisan lang:publish` first if your app has no `lang` folder).

## What the rule checks

The rule trims and lowercases the value, takes the part after `@`, and looks it up in this order:

1. The `whitelist` config. A match always passes.
2. The bundled list of about 3,750 domains plus every `.txt` file in your `blacklist_file` directory, which includes the files written by the sync command.
3. Parent domains, when `block_subdomains` is on. `john@mail.mailinator.com` fails because `mailinator.com` is listed.

Plain `disposable_email` does not check the address format. That is what Laravel's `email` rule, or the package's [RFC / DNS modes](../advanced/rfc-dns.html), are for.

## Common mistakes

- **Leaving out `required`.** Laravel skips the rule when the field is empty, so an empty optional field passes. Add `required` when the field must be filled.
- **Leaving out `email`.** An address like `user..name@example.com` passes plain `disposable_email`. Keep `email` in the list.
- **Two errors for one bad value.** A value without `@` fails both `email` and `disposable_email`, so the user sees two messages. Put `bail` first to stop at the first failure.
- **Typos in the rule name.** `disposable` or `disposable_emails` is not a rule. Laravel throws a `BadMethodCallException` saying a `validateDisposable...` method does not exist.
- **A domain you expected to fail passes.** It may not be in any list, or it may be whitelisted. Run `Disposable::check($email)->toArray()` to see why, then add it to a [custom blacklist](../domains/blacklist.html) or run the [sync command](../domains/sync.html).

## Related pages

- [Form Request Validation](./form-request.html)
- [Rule Object](./rule-object.html)
- [Manual and API Validation](./manual-api.html)
- [Whitelist](../domains/whitelist.html)

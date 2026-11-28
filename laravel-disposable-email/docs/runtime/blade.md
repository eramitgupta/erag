---
title: "Blade Directives and Helpers"
description: "Use the @disposableEmail Blade conditional to show different markup for disposable addresses, with @else and @unlessdisposableEmail support."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/runtime/blade.md
</div>

# Blade Conditional

Use `@disposableEmail` when a view should look different for a disposable address. Good examples are a badge in an admin user list, a notice on a profile page asking the user to change their email, or hiding a feature until the address is updated. It is for display only. Blocking bad input still belongs in [validation](../validation/basic.html).

## Syntax

The package registers the conditional with `Blade::if`, so the usual forms are available:

```blade
@disposableEmail($email)
    ...
@else
    ...
@enddisposableEmail

@unlessdisposableEmail($email)
    ...
@enddisposableEmail
```

The argument can be a full email or a bare domain. It uses the same lookup as `Disposable::email()`, including the whitelist and the `block_subdomains` setting.

## Full example: admin user list

```blade
<table>
    <thead>
        <tr>
            <th>Email</th>
            <th>Status</th>
        </tr>
    </thead>
    <tbody>
        @foreach ($users as $user)
            <tr>
                <td>{{ $user->email }}</td>
                <td>
                    @disposableEmail($user->email ?? '')
                        <span>Disposable</span>
                    @else
                        <span>OK</span>
                    @enddisposableEmail
                </td>
            </tr>
        @endforeach
    </tbody>
</table>
```

## What you get back

For a user with `john@mailinator.com` the status cell renders `Disposable`. For `john@gmail.com` it renders `OK`. A whitelisted domain renders `OK`.

A malformed value such as `not-an-email` also renders the `@else` branch, because the conditional only looks for a listed domain. It does not check the format.

## Common mistakes

- **Passing `null`.** The conditional takes a string. A `null` email throws a `ViewException` that says the argument must be of type string. Use `$user->email ?? ''`.
- **Using the wrong name.** The directive is `@disposableEmail`, in camel case. `@disposable` and `@notdisposable` do not exist. Blade prints unknown directives as plain text, and an `@else` inside one fails with `syntax error, unexpected token "else"`.
- **The directive shows as text.** If `@disposableEmail` itself appears in the page, or you get that same syntax error, the package service provider is not loaded. See [Setup and Blade Help](../help/setup-blade.html).
- **Relying on it for security.** Hiding a button does not stop a request. Validate on the server too.
- **Slow pages with long lists.** Each call checks the lists again. Without caching that means reading every `.txt` file in `blacklist_file` for every row. Turn on [caching](../advanced/cache.html) for large tables, or work out the flag once in the controller.

## Related pages

- [Runtime Checks](./checks.html)
- [Setup and Blade Help](../help/setup-blade.html)
- [Basic Validation](../validation/basic.html)

---
title: "Manual and API Validation"
description: "Validate disposable email addresses programmatically in REST API controllers, manual Validator instances, and middleware pipelines."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-disposable-email/docs/validation/manual-api.md
</div>

# Manual and API Validation

Create a validator yourself when the data does not come from the current HTTP request, or when you want to decide what happens on failure. Common cases are JSON API endpoints, CSV imports, queued jobs, and Artisan commands. The `disposable_email` rule behaves the same here as in a form.

## API controller

```php
<?php

namespace App\Http\Controllers\Api;

use App\Http\Controllers\Controller;
use App\Models\Subscriber;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Validator;

class SubscriberController extends Controller
{
    public function store(Request $request): JsonResponse
    {
        $validator = Validator::make($request->all(), [
            'email' => ['bail', 'required', 'string', 'email', 'disposable_email'],
        ]);

        if ($validator->fails()) {
            return response()->json([
                'errors' => $validator->errors(),
            ], 422);
        }

        $subscriber = Subscriber::create($validator->validated());

        return response()->json($subscriber, 201);
    }
}
```

If you are happy with Laravel's standard error response, call `$request->validate([...])` instead. Laravel returns the 422 response for you when the client sends `Accept: application/json`.

## Validating many addresses

Use a wildcard rule to check every row of an import at once:

```php
$validator = Validator::make(['contacts' => $rows], [
    'contacts' => ['required', 'array'],
    'contacts.*.email' => ['bail', 'required', 'string', 'email', 'disposable_email'],
]);

foreach ($validator->errors()->get('contacts.*.email') as $field => $messages) {
    logger()->warning("Skipped {$field}", $messages);
}
```

## What you get back

For `{"email": "john@mailinator.com"}` the response from the controller above is:

```json
{
    "errors": {
        "email": [
            "The email belongs to an unauthorized email provider."
        ]
    }
}
```

`$validator->errors()->first('email')` returns the same sentence as a plain string. In the wildcard example the field name is part of the message, for example "The contacts.0.email belongs to an unauthorized email provider."

If you only need a yes or no answer and no error message, skip the validator and use the [runtime checks](../runtime/checks.html) instead.

## Common mistakes

- **The API returns a redirect instead of JSON.** `$request->validate()` only answers with JSON when the client asks for it. Send `Accept: application/json`, or build the response yourself as above.
- **A server error when a client sends an array.** The rule casts the value to a string. If a client sends `"email": ["a@b.com"]`, PHP raises an array-to-string conversion error. Put `bail` and `string` before `disposable_email` so bad types stop early.
- **A server error from a mode name.** `disposable_email:mx` throws `InvalidArgumentException: Unsupported disposable email validation mode [mx].` This is a 500, not a 422, so fix it in code. The valid modes are on the [RFC / DNS](../advanced/rfc-dns.html) page.
- **Slow imports.** Without caching, each check reads every `.txt` file in `blacklist_file`. For large imports with a synced list, turn on [caching](../advanced/cache.html).

## Related pages

- [Runtime Checks](../runtime/checks.html)
- [Basic Validation](./basic.html)
- [Detailed Result](../runtime/result.html)

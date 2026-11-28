---
title: "Dynamic Logo and Icon Uploads"
description: "Let admins upload a new PWA logo with PWA::processLogo(), which checks PNG type, 512x512 minimum size and a 1 MB limit, then saves public/logo.png."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-pwa/docs/logo-upload.md
</div>

# Dynamic Logo Uploads

`EragLaravelPwa\Core\PWA::processLogo()` validates an uploaded PNG and saves it as `public/logo.png`, which is the default app icon. Use it when an admin should be able to change the app icon from a settings page instead of replacing the file on the server.

## 1. Create the Form Input

Create a standard file upload input in your blade layout. The file key name **must be `logo`**:

```html
<form action="/settings/logo" method="POST" enctype="multipart/form-data">
    @csrf
    <label>Upload App Logo</label>
    <input type="file" name="logo" accept=".png">
    <button type="submit">Upload</button>
</form>
```

Add a route that points to the controller below:

```php
use App\Http\Controllers\SettingsController;

Route::post('/settings/logo', [SettingsController::class, 'uploadLogo']);
```

---

## 2. Validation Requirements 🛡

> [!IMPORTANT]
> The logo processor validates the uploaded file with the rule `required|image|mimes:png|dimensions:min_width=512,min_height=512|max:1024`:
> - **Format**: Must be a valid PNG image (`.png`).
> - **Dimensions**: Must be at least **512x512 pixels** to scale well on high-density displays.
> - **File Size**: Must not exceed **1024 KB** (1 MB).

---

## 3. Handle the Controller Action

Call `processLogo()` on the `EragLaravelPwa\Core\PWA` class inside your controller. This is a plain class with a static method, not the [PWA facade](./facade.html). Pass the current request as the parameter:

```php
namespace App\Http\Controllers;

use EragLaravelPwa\Core\PWA;
use Illuminate\Http\Request;
use Illuminate\Routing\Controller;

class SettingsController extends Controller
{
    public function uploadLogo(Request $request)
    {
        // Validates and processes the logo
        $response = PWA::processLogo($request);

        if ($response['status']) {
            return redirect()->back()->with('success', $response['message']);
        }

        // Validation errors come in 'errors', other failures in 'error'
        return redirect()->back()->withErrors($response['errors'] ?? ['logo' => $response['error']]);
    }
}
```

## What it returns

`processLogo()` catches validation errors and other exceptions itself and returns an array with a `status` key:

| Case | Array |
| ---- | ----- |
| Saved | `['status' => true, 'message' => 'Logo updated successfully!', 'path' => asset('logo.png')]` |
| Validation failed | `['status' => false, 'errors' => [...]]`, the errors keyed by field, for example `logo` |
| Anything else (for example a write error) | `['status' => false, 'error' => 'Something went wrong. Please try again.']` |

Because validation errors are caught and returned, Laravel does not redirect back automatically. You have to send them back yourself, as the controller above does.

## Behind the Scenes

- The helper checks if the file is valid and meets the size, format, and dimension thresholds.
- If validation passes, it deletes the existing `public/logo.png` and moves the upload there.
- The new logo is served at `https://yourdomain.com/logo.png`. `manifest.json` does not need to change, because its icon `src` is already `logo.png`.

## Common mistakes

- **Missing `enctype="multipart/form-data"`.** Without it no file is sent and validation fails with a required error.
- **Another input name.** The helper only reads `logo`.
- **A custom icon path.** If the first entry in `manifest.icons` points to another file, such as `images/app-icon.png`, the upload still goes to `public/logo.png` and your icon does not change. Keep `logo.png` as the first icon when you use this helper.
- **Importing the facade instead.** `EragLaravelPwa\Facades\PWA` has no `processLogo()` method.

Related: [Configuration](./configuration.html) for the `icons` list.

::: tip Related guide
[Laravel PWA icons and splash screens](https://erag.in/blog/laravel-pwa-icons-splash-screen.html) covers maskable icons for Android and launch images for iOS.
:::

---
title: "Laravel and Inertia Setup for the Vue 3 Rich Text Editor"
description: "Add the Vue 3 rich text editor to a Laravel and Inertia v3 app: save HTML, validate image uploads, mention users, fill merge tags, and clean the HTML."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/laravel-integration.md
</div>


# Add the Vue 3 editor to a Laravel and Inertia app

Build an edit page in Laravel and Inertia.js v3 that saves HTML, uploads images, mentions users, and fills merge tags. Each step adds one feature, so stop when you have what you need, but always do Step 9.

The examples edit a `Post` model with a `body` column. They use [Wayfinder](https://github.com/laravel/wayfinder) for typed routes. Without Wayfinder, pass a URL instead, such as `form.put('/posts/1')`.

New to the editor? Read [using the Editor component](./usage.html) first.

## Step 1: Install the editor

```bash
npm install @erag/text-editor-vue
```

Import the styles once, in `resources/js/app.ts`:

```ts
import '@erag/text-editor-vue/style.css';
```

## Step 2: Add the editor to an Inertia page

Bind the editor to an Inertia form with `v-model`. Create `resources/js/pages/posts/Edit.vue`:

```vue
<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import PostController from '@/actions/App/Http/Controllers/PostController';

const props = defineProps<{
    post: { id: number; body: string | null };
}>();

const form = useForm({ body: props.post.body ?? '' });

const editorConfig: EditorInit = {
    height: 420,
};

function save(): void {
    form.submit(PostController.update(props.post.id));
}
</script>

<template>
    <form @submit.prevent="save">
        <Editor
            v-model="form.body"
            :init="editorConfig"
            :disabled="form.processing"
            aria-label="Post body"
        />
        <p v-if="form.errors.body">{{ form.errors.body }}</p>
        <button type="submit" :disabled="form.processing">Save</button>
    </form>
</template>
```

Add the routes in `routes/web.php`:

```php
use App\Http\Controllers\PostController;
use Illuminate\Support\Facades\Route;

Route::middleware('auth')->group(function () {
    Route::get('/posts/{post}/edit', [PostController::class, 'edit']);
    Route::put('/posts/{post}', [PostController::class, 'update']);
});
```

Then the controller:

```php
namespace App\Http\Controllers;

use App\Actions\CleanEditorHtml;
use App\Models\Post;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;
use Inertia\Inertia;
use Inertia\Response;

class PostController extends Controller
{
    public function edit(Post $post): Response
    {
        Gate::authorize('update', $post);

        return Inertia::render('posts/Edit', [
            'post' => $post->only('id', 'body'),
        ]);
    }

    public function update(Request $request, Post $post, CleanEditorHtml $cleanEditorHtml): RedirectResponse
    {
        Gate::authorize('update', $post);

        $validated = $request->validate([
            'body' => ['nullable', 'string', 'max:500000'],
        ]);

        $post->update([
            'body' => $cleanEditorHtml->handle($validated['body'] ?? ''),
        ]);

        return back();
    }
}
```

- `CleanEditorHtml` is the class you create in [Step 9](#step-9-clean-the-html-on-the-server). Do not save the HTML without it.
- `Gate::authorize()` needs a policy for your model, with an `update` method.
- Use a `longText` column for `body`. In MySQL, a `text` column holds only 64 KB.

## Step 3: Upload images from the editor

Give the editor an upload function that uses Inertia's `useHttp`. It sends the CSRF token for you. Add this to the `<script setup>` of your page:

```ts
import { useForm, useHttp } from '@inertiajs/vue3';
import {
    Editor,
    type EditorInit,
    type ImagesUploadHandler,
} from '@erag/text-editor-vue';
import EditorImageController from '@/actions/App/Http/Controllers/EditorImageController';

const imageUpload = useHttp<{ file: File | null }, { url: string }>({
    file: null,
});

const uploadImage: ImagesUploadHandler = async (blobInfo, progress) => {
    const blob = blobInfo.blob();
    imageUpload.file = new File([blob], blobInfo.filename(), {
        type: blob.type,
    });

    const response = await imageUpload.submit(EditorImageController.store(), {
        onProgress: (event) => progress(event.percentage ?? 0),
    });

    if (!response) {
        throw new Error(
            imageUpload.errors.file ?? 'The image could not be uploaded.',
        );
    }

    return response.url;
};

const editorConfig: EditorInit = {
    height: 420,
    imagesUploadHandler: uploadImage,
};
```

When Laravel's validation fails, `useHttp` returns nothing and fills `errors`. Throwing that message shows it to the user in the editor.

## Step 4: Validate and store images in Laravel

The browser already checks the type and size, but anyone can skip the browser. Check again on the server.

`app/Http/Requests/StoreEditorImageRequest.php`:

```php
namespace App\Http\Requests;

use Illuminate\Foundation\Http\FormRequest;

class StoreEditorImageRequest extends FormRequest
{
    /**
     * @return array<string, list<string>>
     */
    public function rules(): array
    {
        return [
            'file' => [
                'bail',
                'required',
                'image',
                'mimes:jpg,jpeg,png,gif,webp',
                'extensions:jpg,jpeg,png,gif,webp',
                'max:5120',
                'dimensions:max_width=8000,max_height=8000',
            ],
        ];
    }
}
```

`mimes` reads the file's contents and `extensions` checks its name. `max:5120` is 5 MB, the same as the editor's default limit. Do not allow SVG files: they can contain scripts.

`app/Http/Controllers/EditorImageController.php`:

```php
namespace App\Http\Controllers;

use App\Http\Requests\StoreEditorImageRequest;
use Illuminate\Http\JsonResponse;
use Illuminate\Support\Facades\Storage;

class EditorImageController extends Controller
{
    public function store(StoreEditorImageRequest $request): JsonResponse
    {
        $path = $request->file('file')->store("editor-images/{$request->user()->id}", 'public');

        abort_if($path === false, 500, 'The image could not be stored.');

        return response()->json(['url' => Storage::disk('public')->url($path)], 201);
    }
}
```

Each user gets their own folder, which keeps deleting safe in the next step. `store()` also picks a random file name.

Add the route inside the `auth` group, and import the controller at the top of the file:

```php
Route::post('/editor-images', [EditorImageController::class, 'store']);
```

Then make the public disk reachable from the web, once per server:

```bash
php artisan storage:link
```

If larger images fail, check `upload_max_filesize` and `post_max_size` in your PHP settings. PHP allows only 2 MB per file by default.

## Step 5: Delete images from storage

With `imagesDeleteHandler`, the delete button on an image also removes the file. The image stays in the content if your function throws. Add this to your page:

```ts
import type { ImagesDeleteHandler } from '@erag/text-editor-vue';

const imageDelete = useHttp({ src: '' });

const deleteImage: ImagesDeleteHandler = async (image) => {
    // Images added by URL are not in our storage.
    if (!image.src.includes('/editor-images/')) {
        return;
    }

    imageDelete.src = image.src;
    await imageDelete.submit(EditorImageController.destroy());

    if (imageDelete.hasErrors) {
        throw new Error('The image could not be deleted.');
    }
};

const editorConfig: EditorInit = {
    height: 420,
    imagesUploadHandler: uploadImage,
    imagesDeleteHandler: deleteImage,
};
```

Add the method and its two imports to `EditorImageController`:

```php
use Illuminate\Http\Request;
use Illuminate\Http\Response;

public function destroy(Request $request): Response
{
    $validated = $request->validate([
        'src' => ['required', 'string', 'max:2048'],
    ]);

    $name = basename((string) parse_url($validated['src'], PHP_URL_PATH));

    Storage::disk('public')->delete("editor-images/{$request->user()->id}/{$name}");

    return response()->noContent();
}
```

And its route:

```php
Route::delete('/editor-images', [EditorImageController::class, 'destroy']);
```

Never pass the URL from the browser straight to `delete()`. This code uses only the file name and looks only in the user's own folder, so nobody can delete someone else's files.

The handler runs only for the delete button, not when someone removes an image with the keyboard. See [deleting images](./image-upload.html#delete-images-from-your-server) for the details.

## Step 6: Mention users from your database

Typing `@` can search your `users` table. Add a route that returns the fields the editor needs:

```php
use App\Models\User;
use Illuminate\Http\Request;

Route::get('/mentions', function (Request $request) {
    $search = $request->string('q')->trim()->value();

    return User::query()
        ->where('name', 'like', "%{$search}%")
        ->orderBy('name')
        ->limit(8)
        ->get()
        ->map(fn (User $user): array => [
            'id' => $user->id,
            'label' => $user->name,
        ]);
})->middleware('auth');
```

Return only what every signed-in user may see. The ID and label are saved in the HTML.

Then search it from your page:

```ts
import type { MentionItem } from '@erag/text-editor-vue';

async function searchUsers(
    query: string,
    signal: AbortSignal,
): Promise<MentionItem[]> {
    const response = await fetch(`/mentions?q=${encodeURIComponent(query)}`, {
        signal,
        headers: { Accept: 'application/json' },
    });

    if (!response.ok) {
        throw new Error('Mention search failed.');
    }

    return (await response.json()) as MentionItem[];
}
```

You connect it to the editor in the next step. See [mentions](./mentions.html) for all options.

## Step 7: Add merge tags and templates

[Merge tags](./merge-tags.html) are placeholders you fill in later. [Templates](./templates.html) are ready-made content, and they can contain merge tags.

Here is the config with every feature from this guide:

```ts
const editorConfig: EditorInit = {
    height: 420,
    imagesUploadHandler: uploadImage,
    imagesDeleteHandler: deleteImage,
    mentions: {
        enabled: true,
        items: searchUsers,
    },
    mergeTags: {
        items: [
            { value: 'client.name', name: 'Client name', group: 'Client' },
            { value: 'proposal.number', name: 'Proposal number' },
        ],
    },
    templates: {
        items: [
            {
                id: 'welcome',
                label: 'Welcome',
                description: 'First message to a new client',
                content: '<p>Dear {{client.name}}, welcome!</p>',
            },
        ],
    },
};
```

If the lists come from Laravel, pass them as page props and use `computed<EditorInit>()` so the editor follows changes.

## Step 8: Fill merge tags in Laravel

Keep the placeholders in your database, and fill them when you send or show the content. Create `app/Actions/FillMergeTags.php`:

```php
namespace App\Actions;

use Dom\HTMLDocument;

class FillMergeTags
{
    /**
     * @param  array<string, string>  $values  Tag names without braces, such as "client.name".
     */
    public function handle(string $html, array $values): string
    {
        $root = HTMLDocument::createEmpty()->createElement('div');
        $root->innerHTML = $html;

        // Turn each chip into plain text, so chips and typed tags are filled the same way.
        foreach (iterator_to_array($root->querySelectorAll('span[data-erag-merge-tag="true"]')) as $chip) {
            $chip->replaceWith($chip->getAttribute('data-erag-merge-tag-value') ?? '');
        }

        return preg_replace_callback(
            '/\{\{\s*([^{}]+?)\s*\}\}/u',
            fn (array $match): string => isset($values[$match[1]]) ? e($values[$match[1]]) : $match[0],
            $root->innerHTML,
        );
    }
}
```

Use it where you send the content, and clean the result with the class from Step 9:

```php
$html = $fillMergeTags->handle($post->body, [
    'client.name' => $client->name,
    'proposal.number' => $proposal->number,
]);

$html = $cleanEditorHtml->handle($html);
```

- `e()` escapes each value, so a client name cannot add HTML.
- Tags that are not in your list stay as they are.
- Print the result in Blade with `{!! $html !!}`.

::: danger Never compile saved HTML as Blade
Do not pass editor content to `Blade::render()`. Merge tags look like Blade code, so anyone who can edit the content could run PHP on your server.
:::

## Step 9: Clean the HTML on the server

The editor cleans HTML in the browser, but a request can skip the browser. Clean the HTML in Laravel every time you save it.

The class below keeps the same tags and attributes as the editor's default settings. Everything else is removed: scripts, event handlers, unsafe links, and unknown styles. Create `app/Actions/CleanEditorHtml.php`:

::: details Show CleanEditorHtml.php

```php
namespace App\Actions;

use Dom\Element;
use Dom\HTMLDocument;

class CleanEditorHtml
{
    /** Tags to keep, each with the extra attributes it may have. */
    private const TAGS = [
        'p' => [], 'br' => [], 'div' => [], 'strong' => [], 'b' => [], 'em' => [], 'i' => [],
        'u' => [], 's' => [], 'strike' => [], 'sup' => [], 'sub' => [], 'code' => [], 'pre' => [],
        'blockquote' => [], 'h1' => [], 'h2' => [], 'h3' => [], 'h4' => [], 'h5' => [], 'h6' => [],
        'ol' => [], 'figure' => [], 'figcaption' => [], 'thead' => [], 'tbody' => [], 'tfoot' => [],
        'tr' => [], 'caption' => [], 'hr' => [],
        'span' => [
            'contenteditable', 'data-erag-mention', 'data-erag-mention-id',
            'data-erag-mention-label', 'data-erag-mention-value', 'data-erag-merge-tag',
            'data-erag-merge-tag-value', 'data-erag-merge-tag-name',
        ],
        'ul' => ['data-erag-checklist'],
        'li' => ['data-erag-checklist-item'],
        'input' => ['type', 'checked', 'contenteditable', 'data-erag-checklist-checkbox'],
        'a' => ['href', 'target', 'rel', 'name'],
        'img' => ['src', 'alt', 'width', 'height'],
        'table' => ['width', 'cellpadding', 'cellspacing', 'border'],
        'td' => ['colspan', 'rowspan', 'width', 'height'],
        'th' => ['colspan', 'rowspan', 'scope', 'width', 'height'],
        'video' => ['src', 'controls', 'width', 'height', 'poster'],
        'audio' => ['src', 'controls'],
        'source' => ['src', 'type'],
        'iframe' => ['src', 'width', 'height', 'allow', 'allowfullscreen', 'title'],
    ];

    /** Attributes every kept tag may have. */
    private const ATTRIBUTES = ['class', 'style', 'title', 'dir', 'id'];

    /** CSS properties to keep in style attributes. */
    private const STYLES = [
        'color', 'background', 'background-color', 'font-family', 'font-size', 'font-weight',
        'font-style', 'text-decoration', 'text-align', 'line-height', 'margin', 'margin-left',
        'margin-right', 'padding', 'display', 'list-style-type', 'width', 'height', 'border',
        'border-width', 'border-style', 'border-color', 'border-collapse',
    ];

    /** Tags removed together with their content. Other unknown tags only lose the tag. */
    private const REMOVE = [
        'script', 'style', 'noscript', 'template', 'object', 'embed', 'applet', 'svg', 'math',
        'title', 'textarea', 'select', 'xmp', 'noembed', 'noframes', 'frameset', 'frame', 'head',
        'meta', 'link', 'base',
    ];

    public function handle(string $html): string
    {
        $root = HTMLDocument::createEmpty()->createElement('div');
        $root->innerHTML = $html;

        foreach (iterator_to_array($root->querySelectorAll('*')) as $element) {
            if ($root->contains($element)) {
                $this->cleanElement($element);
            }
        }

        return $root->innerHTML;
    }

    private function cleanElement(Element $element): void
    {
        $tag = $element->localName;

        if (in_array($tag, self::REMOVE, true)) {
            $element->remove();

            return;
        }

        if (! array_key_exists($tag, self::TAGS)) {
            $element->replaceWith(...iterator_to_array($element->childNodes));

            return;
        }

        foreach (iterator_to_array($element->attributes) as $attribute) {
            $value = $this->cleanAttribute($tag, strtolower($attribute->name), $attribute->value);

            $value === null
                ? $element->removeAttribute($attribute->name)
                : $element->setAttribute($attribute->name, $value);
        }

        $isChecklistBox = $element->getAttribute('type') === 'checkbox'
            && $element->getAttribute('data-erag-checklist-checkbox') === 'true';
        $isHttpsFrame = str_starts_with(strtolower($element->getAttribute('src') ?? ''), 'https://');

        if (($tag === 'input' && ! $isChecklistBox) || ($tag === 'iframe' && ! $isHttpsFrame)) {
            $element->remove();
        } elseif ($tag === 'iframe') {
            $element->setAttribute('sandbox', 'allow-same-origin allow-presentation');
        } elseif ($tag === 'a' && $element->hasAttribute('target')) {
            $element->setAttribute('rel', 'noopener noreferrer');
        }
    }

    /** Returns the value to keep, or null to remove the attribute. */
    private function cleanAttribute(string $tag, string $name, string $value): ?string
    {
        if (! in_array($name, [...self::ATTRIBUTES, ...self::TAGS[$tag]], true)) {
            return null;
        }

        return match ($name) {
            'href', 'src', 'poster' => $this->isSafeUrl($value, $tag === 'img') ? $value : null,
            'contenteditable' => $value === 'false' ? $value : null,
            'style' => $this->cleanStyle($value) ?: null,
            default => $value,
        };
    }

    private function isSafeUrl(string $value, bool $allowDataImage): bool
    {
        // Browsers ignore tabs and line breaks in a URL, so "java\tscript:" still runs.
        $url = trim(str_replace(["\t", "\n", "\r"], '', $value), "\x00..\x20");

        if ($url === '' || preg_match('/[\x00-\x1F\x7F]/', $url)) {
            return false;
        }

        if ($allowDataImage && preg_match('#^data:image/(png|jpeg|gif|webp);base64,#i', $url)) {
            return true;
        }

        return preg_match('/^(https?|mailto|tel):/i', $url) || ! preg_match('/^[a-z][a-z\d+.-]*:/i', $url);
    }

    private function cleanStyle(string $value): string
    {
        $rules = [];

        foreach (explode(';', $value) as $rule) {
            [$name, $setting] = array_map(trim(...), [...explode(':', $rule, 2), '']);

            if ($setting !== ''
                && in_array(strtolower($name), self::STYLES, true)
                && ! preg_match('/url\s*\(|expression|javascript:|image-set|\\\\|\/\*|[<>]/i', $setting)) {
                $rules[] = "{$name}:{$setting}";
            }
        }

        return implode(';', $rules);
    }
}
```

:::

- **PHP version:** this class and `FillMergeTags` use `Dom\HTMLDocument`, which needs PHP 8.4 or newer.
- **Custom allowlist:** if you change `allowedTags` or `allowedAttributes` in the editor, change `TAGS` and `ATTRIBUTES` here too.
- **Prefer a library?** A maintained sanitizer such as HTML Purifier works as well. Allow the mention and merge tag attributes listed in [security and sanitization](./security.html).

Test the class with your own content before you go live, and include some unsafe HTML:

```php
use App\Actions\CleanEditorHtml;

it('removes unsafe HTML from editor content', function () {
    $html = app(CleanEditorHtml::class)->handle(
        '<p onclick="alert(1)">Hi</p><script>alert(1)</script><a href="javascript:alert(1)">link</a>',
    );

    expect($html)->toBe('<p>Hi</p><a>link</a>');
});
```

To show saved HTML on a page later, follow [security and sanitization](./security.html).

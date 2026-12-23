---
title: "Vue 3 Editor Image Upload, Paste and Resize"
description: "Upload images in the Vue 3 rich text editor by URL or with your own handler. Limit type and size, handle paste errors, resize images, and delete files."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/image-upload.md
</div>


# Image uploads in the Vue 3 editor

Let people pick, drop, or paste an image, send it to your server, and place it in the text. You provide the upload address or an upload function. The editor does the rest.

## Quick start: upload to a URL

Set `imagesUploadUrl`. The editor sends each file there as a `POST` request, in a form field named `file`.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');

const editorConfig: EditorInit = {
    imagesUploadUrl: '/api/editor-images',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

Your server stores the file and answers with its address:

```json
{ "url": "https://example.com/images/photo.jpg" }
```

### Change the request or response

Use these options when your API needs headers, another field name, or a different response:

```ts
const editorConfig: EditorInit = {
    imagesUploadUrl: '/api/editor-images',
    uploadFieldName: 'image',
    uploadHeaders: { Accept: 'application/json' },
    uploadCredentials: 'include',
    resolveUploadedImageUrl: (response: unknown) => {
        const { data } = response as { data?: { url?: string } };

        if (!data?.url) {
            throw new Error('The server did not return an image URL.');
        }

        return data.url;
    },
};
```

Do not set the `Content-Type` header. The browser adds the right one for file uploads.

## Use your own upload function

Use `imagesUploadHandler` when you want your own HTTP client, a real progress bar, or the server's own error messages. Return the final image URL, or throw an error.

```ts
import type { EditorInit, ImagesUploadHandler } from '@erag/text-editor-vue';

const uploadImage: ImagesUploadHandler = async (blobInfo, progress) => {
    const body = new FormData();
    body.append('file', blobInfo.blob(), blobInfo.filename());

    progress(10);

    const response = await fetch('/api/editor-images', {
        method: 'POST',
        headers: { Accept: 'application/json' },
        body,
    });

    if (!response.ok) {
        throw new Error('The image could not be uploaded.');
    }

    const data = (await response.json()) as { url: string };
    progress(100);

    return data.url;
};

const editorConfig: EditorInit = {
    imagesUploadHandler: uploadImage,
};
```

- `progress()` takes a number from 0 to 100.
- The message of the error you throw is shown to the user.
- If you set both a handler and `imagesUploadUrl`, the handler is used.

`blobInfo` gives you the file:

| Method       | Returns                                           |
| ------------ | ------------------------------------------------- |
| `blob()`     | The file as a `Blob`.                             |
| `filename()` | The file name with its extension.                 |
| `name()`     | The file name without its extension.              |
| `base64()`   | The file as a Base64 string.                      |
| `blobUri()`  | A temporary `blob:` URL, valid during the upload. |
| `id()`       | A unique ID for this upload.                      |

## How people add images

The `image` toolbar button and **Insert → Image** open a small card at the caret. There people can:

- drop a file on the card or choose one from their device,
- enter an image URL,
- press `Escape` to cancel.

A failed upload keeps the card open and shows the error, so they can try again. No broken image is added.

Closing the card cancels a running `imagesUploadUrl` request. The editor cannot cancel your own handler, but it ignores the result.

An uploaded image gets its file name as `alt` text. An image added by URL gets an empty `alt`.

## Pasted images

People can also paste an image into the text. It uploads in the background, without the card or a progress bar. Only the first image in a paste is uploaded.

Pasting needs both `pasteImages` and `automaticUploads`, which are on by default. If you turn one off, the editor pastes the text or HTML from the clipboard instead. HTML copied from a web page can still contain an image that links to the original site.

### Handle a failed paste with `image-upload-error`

When a pasted image cannot be uploaded, the editor shows the message at the top of the content until the user dismisses it or pastes again. It also fires `image-upload-error`, so you can log the problem or show your own notice.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type ImageUploadErrorEvent,
} from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    imagesUploadUrl: '/api/editor-images',
};

function handleUploadError(event: ImageUploadErrorEvent): void {
    console.error(`${event.file.name}: ${event.message}`);
}
</script>

<template>
    <Editor
        v-model="content"
        :init="editorConfig"
        @image-upload-error="handleUploadError"
    />
</template>
```

| Payload   | Type     | What it is                       |
| --------- | -------- | -------------------------------- |
| `file`    | `File`   | The image that was not uploaded. |
| `message` | `string` | The message shown to the user.   |

This event is only for pasted images. Errors in the upload card are shown in the card and do not fire it.

## Resize and align images

Click an image to select it, then drag a corner to resize it. The proportions stay the same. An image cannot be made narrower than 120 px or shorter than 80 px.

While an image is selected, the left, center, and right alignment buttons move the image instead of the text.

`imageDefaultWidth` sets the width of every new image, 320 px by default. Small images are stretched to it too. Set it to `0` to insert images at their own size.

::: tip
`imageResize: false` turns off image selection completely. That removes the resize handles, image alignment, and the delete button.
:::

## Delete images from your server

A selected image has a delete button. On its own, it only removes the image from the content. Add `imagesDeleteHandler` to delete the file from your server first:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type ImageDeleteInfo,
    type ImagesDeleteHandler,
} from '@erag/text-editor-vue';

const content = shallowRef('');

const deleteImage: ImagesDeleteHandler = async (image) => {
    const response = await fetch('/api/editor-images', {
        method: 'DELETE',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
        },
        body: JSON.stringify({ src: image.src }),
    });

    if (!response.ok) {
        throw new Error('The image could not be deleted.');
    }
};

const editorConfig: EditorInit = {
    imagesUploadUrl: '/api/editor-images',
    imagesDeleteHandler: deleteImage,
};

function handleImageRemove(image: ImageDeleteInfo): void {
    console.log('Removed', image.src);
}
</script>

<template>
    <Editor
        v-model="content"
        :init="editorConfig"
        @image-remove="handleImageRemove"
    />
</template>
```

The editor waits for your function. If it throws, the image stays in the content.

`image-remove` fires after the image is gone. Your handler and the event both get `src`, `alt`, `width`, and `height`, with the size as shown on screen.

Three things to know:

- Both run only for the delete button. An image removed with `Backspace`, a cut, or a replaced selection does not call them, so clean up unused files on your server from time to time.
- The handler also runs for images added by URL. Check on your server that the file is yours before you delete it.
- Undo can bring the image back into the content, but not the deleted file.

## Image options

| Option                    | Type                     | Default              | What it does                                                                         |
| ------------------------- | ------------------------ | -------------------- | ------------------------------------------------------------------------------------ |
| `imagesUploadUrl`         | `string`                 | —                    | Address that receives the files.                                                     |
| `imagesUploadHandler`     | `ImagesUploadHandler`    | —                    | Your own upload function.                                                            |
| `imagesDeleteHandler`     | `ImagesDeleteHandler`    | —                    | Runs before the delete button removes an image.                                      |
| `uploadFieldName`         | `string`                 | `'file'`             | Form field name for `imagesUploadUrl`.                                               |
| `uploadHeaders`           | `Record<string, string>` | `{}`                 | Headers for `imagesUploadUrl`.                                                       |
| `uploadCredentials`       | `RequestCredentials`     | `'same-origin'`      | Whether `imagesUploadUrl` requests send cookies. Use `'include'` for another domain. |
| `resolveUploadedImageUrl` | `(response) => string`   | Reads `url`          | Gets the image URL from your response. It can be async.                              |
| `acceptedFormats`         | `string[]`               | JPEG, PNG, WebP, GIF | Allowed MIME types.                                                                  |
| `maxImageSize`            | `number`                 | `5 * 1024 * 1024`    | Largest file in bytes, 5 MB by default.                                              |
| `pasteImages`             | `boolean`                | `true`               | Uploads images pasted into the text.                                                 |
| `automaticUploads`        | `boolean`                | `true`               | Must also be on for pasted images. It does not affect the upload card.               |
| `imageFilePicker`         | `boolean`                | `true`               | Lets people drop or choose a file in the card.                                       |
| `imageUrlInput`           | `boolean`                | `true`               | Lets people enter an image URL in the card.                                          |
| `imageResize`             | `boolean`                | `true`               | Lets people select an image to resize, align, or delete it.                          |
| `imageDefaultWidth`       | `number`                 | `320`                | Width in pixels for new images.                                                      |

## Upload error messages

| Message                                                                         | What to do                                                                   |
| ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| `Invalid image type.`                                                           | Add the type to `acceptedFormats`, or use another file.                      |
| `Image exceeds the 5 MB limit.`                                                 | Raise `maxImageSize`, or use a smaller file.                                 |
| `No image upload handler or URL was configured.`                                | Set `imagesUploadUrl` or `imagesUploadHandler`.                              |
| `Image upload failed (422).`                                                    | Your server refused the file. The number is the HTTP status.                 |
| `The upload response did not contain a URL. Configure resolveUploadedImageUrl.` | Return `{ "url": "..." }`, or set `resolveUploadedImageUrl`.                 |
| `The image could not be inserted.`                                              | The returned URL is not allowed. Return an `http`, `https`, or relative URL. |

If you do not want uploads at all, set `imageFilePicker: false` and `pasteImages: false`. People can then add images only by URL.

::: warning Check every file on your server
The type and size checks here help honest users, but anyone can send a request straight to your upload address. Check the type, size, and permissions again on the server. The [Laravel guide](./laravel-integration.html) has a complete example.
:::

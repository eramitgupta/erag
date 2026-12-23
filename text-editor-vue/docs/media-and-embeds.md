---
title: "Embed Video, Audio and iframes in the Vue 3 Editor"
description: "Let users insert video, audio and sandboxed HTTPS iframes from a URL in the Vue 3 editor, and learn why YouTube players need an extra step on your page."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/media-and-embeds.md
</div>


# Video, audio and embeds in the Vue 3 editor

The media dialog inserts a video, an audio player or an iframe from a URL. Users open it with the toolbar button or **Insert → Media**. It is on by default.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    menubar: ['insert'],
    toolbar: 'undo redo | bold italic | media',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

If you pass your own `plugins` list, include `'media'`, or the button and menu item disappear.

## Insert video, audio or an iframe

| Media type   | Fields                                  | Result                             |
| ------------ | --------------------------------------- | ---------------------------------- |
| Video        | Source URL, Width, Height, Poster image | `<video controls>`                 |
| Audio        | Source URL                              | `<audio controls>`                 |
| Secure embed | Source URL, Width, Height               | A sandboxed `<iframe>`, HTTPS only |

Width and height start at 640 × 360. The poster image is optional.

The saved HTML looks like this:

```html
<video src="/media/demo.mp4" width="640" height="360" controls></video>

<audio src="/media/demo.mp3" controls></audio>

<iframe
    src="https://www.youtube.com/embed/VIDEO_ID"
    width="640"
    height="360"
    sandbox="allow-same-origin allow-presentation"
    title="Embedded media"
></iframe>
```

Good to know:

- The dialog takes a URL, not embed code. From an `<iframe>` snippet, copy only the address in `src`.
- It does not upload files. Upload the video or audio first, then paste its URL.
- There is no edit dialog for inserted media. Change it in [Source code](./code-and-preview.html), or delete it and insert it again.

## Embed YouTube and Vimeo videos

Use the embed address, such as `https://www.youtube.com/embed/VIDEO_ID`, not the normal watch page.

::: warning The player may stay blank in the editor
The editor puts a strict `sandbox` on every iframe, and it does not allow scripts. YouTube and Vimeo players need scripts, so they may not play in the editor, in the preview or in the saved HTML.
:::

To make them play on your public page, check the host on your server and write the iframe again with the permissions the player needs. [Embedding YouTube videos in a rich text editor](https://erag.in/blog/rich-text-editor-embed-youtube.html) shows how to do this in Laravel.

## Which media URLs are allowed

- Video and audio accept `http:`, `https:`, `blob:` and relative URLs.
- Iframes must start with `https://`.
- Unsafe URLs such as `javascript:` are refused. An unsafe poster image is left out.
- Set `relativeUrls: false` to refuse relative URLs. This also applies to links and images.

The editor does not limit which HTTPS sites can be embedded. If that matters, check the host on your server. See [security and sanitization](./security.html).

For normal links, see [links and anchors](./links-and-anchors.html).

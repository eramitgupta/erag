---
title: "Add Links and Anchors in the Vue 3 Rich Text Editor"
description: "Let users add, edit and remove links in the Vue 3 editor, open them in a new window, block unsafe URLs, and add anchors to link to a place on the page."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/links-and-anchors.md
</div>


# Links and anchors in the Vue 3 editor

Users add a link with the toolbar button, **Insert → Link** or `Ctrl+K` / `Cmd+K`. An anchor is an invisible bookmark that a link can jump to. Both are on by default.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef(
    '<p>Read the <a href="https://example.com">guide</a>.</p>',
);

const editorConfig: EditorInit = {
    menubar: ['insert'],
    toolbar: 'undo redo | bold italic | link',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

If you pass your own `plugins` list, include `'link'` and `'anchor'`, or their button and menu items disappear.

## Add or edit a link

Select some text, or put the caret in an existing link, then open the link dialog:

| Field           | What it sets                                                                                 |
| --------------- | -------------------------------------------------------------------------------------------- |
| URL             | The address (`href`)                                                                         |
| Text to display | The link text. If you leave it empty, the selected text or the URL is used                   |
| Title           | The `title` attribute, shown as a tooltip                                                    |
| Open link in    | **Current window** or **New window**, which adds `target="_blank" rel="noopener noreferrer"` |

Things to watch:

- Type the full address with `https://`. `example.com` on its own is saved as a relative link.
- The link text is plain text. Saving the dialog removes bold or other formatting inside the link.

## Remove a link

Put the caret in the link, open the dialog and click **Unlink**. The text stays. **Clear formatting** removes links too.

There is no separate unlink button for the toolbar.

## Which URLs are allowed

The dialog accepts `http:`, `https:`, `mailto:`, `tel:` and `blob:` URLs, `#anchor` links and relative URLs. It shows an error for anything else, such as `javascript:`.

To refuse relative URLs, turn them off:

```ts
import type { EditorInit } from '@erag/text-editor-vue';

const editorConfig: EditorInit = {
    relativeUrls: false,
};
```

This also applies to images and media, and to HTML you load through `v-model` while `sanitize` is on. See [security and sanitization](./security.html).

## Link to a place on the page with anchors

1. Put the caret where the link should jump to.
2. Choose **Insert → Anchor**. The editor adds an empty element with a generated ID:

    ```html
    <a id="2f1c7c0e-5f0b-4a55-9d1e-0a4a6f0b7c11" name="anchor"></a>
    ```

3. Open **View → Source code** and copy the `id`. You can also change it to something readable, such as `pricing`.
4. Add a link with `#` and that ID as the URL, for example `#pricing`.

`anchor` is a plugin name, not a toolbar keyword. The anchor is invisible in the editor.

For video, audio and iframes, see [media and embeds](./media-and-embeds.html).

---
title: "Vue 3 Editor Source Code, Preview, Print and Fullscreen"
description: "Let users edit the HTML source, preview and print the content, and work in fullscreen in the Vue 3 editor. Make the source read-only or open dialogs from code."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/code-and-preview.md
</div>


# Source code, preview and fullscreen in the Vue 3 editor

Three tools help users check and focus on their work: **Source code** shows the HTML, **Preview** shows the content without the editor around it, and **Fullscreen** fills the screen. All three are on by default.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('<p>Draft</p>');

const editorConfig: EditorInit = {
    toolbar: 'undo redo | bold italic | code preview fullscreen',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

| Tool        | Toolbar and plugin name | Menu items                              |
| ----------- | ----------------------- | --------------------------------------- |
| Source code | `code`                  | View → Source code, Tools → Source code |
| Preview     | `preview`               | View → Preview, File → Preview          |
| Fullscreen  | `fullscreen`            | View → Fullscreen                       |

If you pass your own `plugins` list, include the ones you want to keep.

## Edit the HTML source

The **Source code** dialog shows the content as HTML. Users can change it and click **Apply**.

**Apply** cleans and repairs the HTML first:

- With `sanitize` on (the default), tags and attributes that are not allowed are removed.
- Loose text and `<div>` elements become paragraphs.
- Lists, tables and other blocks are moved out of paragraphs, headings and inline tags such as `<b>`.
- Repeated tags such as `<b><b>` become one.

So the HTML can look different when you open the dialog again. Text is not lost when the structure is repaired.

### Make the source code read-only

Set `sourceCodeEditable: false` to let users look at the HTML but not change it. The **Apply** button is hidden.

```ts
import type { EditorInit } from '@erag/text-editor-vue';

const editorConfig: EditorInit = {
    sourceCodeEditable: false,
};
```

The dialog is also read-only when the editor is `readonly` or `disabled`.

## Preview the content

**Preview** opens a dialog with only the content, without the toolbar or menus. Users can also press `Ctrl+Shift+P` / `Cmd+Shift+P`. In a `readonly` editor, the toolbar button and menu items work but the shortcut does not.

The preview uses your `contentStyle` option, but not `contentClass` or the CSS of your public page. Content may look different there.

The dialog has a **Print** button. **File → Print** prints the content without opening the preview. See [print only the editor content](./editing-experience.html#print-only-the-editor-content).

## Open the dialogs from your own buttons

Use a template ref to call `openSourceCode()` and `openPreview()`:

```vue
<script setup lang="ts">
import { shallowRef, useTemplateRef } from 'vue';
import { Editor, type EditorInstance } from '@erag/text-editor-vue';

const content = shallowRef('<p>Draft</p>');
const editor = useTemplateRef<EditorInstance>('editor');
</script>

<template>
    <button type="button" @click="editor?.openPreview()">Preview</button>
    <button type="button" @click="editor?.openSourceCode()">View HTML</button>
    <Editor ref="editor" v-model="content" />
</template>
```

These methods work even if you removed the `preview` or `code` plugin. All methods are in the [API reference](./api.html).

## Write in fullscreen

**Fullscreen** makes the editor fill the whole screen. Click the button again or press `Escape` to leave.

If the browser does not allow fullscreen, for example in some iframes, the editor fills the browser window or the iframe instead. `Escape` does not close that version; click the button again.

---
title: "Vue Rich Text Editor API: Props, Events, Slots"
description: "API reference for the Vue 3 Editor component: props, v-model, events, slots, headless controls and the methods you can call through a template ref."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/api.md
</div>


# Vue 3 editor API reference

Everything the `Editor` component accepts, emits and exposes. For the options inside `init`, see the [configuration reference](./configuration.html). For full components you can copy, see the [examples](./examples.html).

## Package exports

```ts
import {
    Editor,
    defaultEditorConfig,
    sanitizeHtml,
} from '@erag/text-editor-vue';
```

| Export                        | What it is                                                                        |
| ----------------------------- | --------------------------------------------------------------------------------- |
| `Editor`                      | The editor component.                                                             |
| `defaultEditorConfig`         | The default options. Read from it, but pass your changes through `init`.          |
| `sanitizeHtml(html, options)` | Cleans an HTML string with the tags, attributes and URL rule you pass.            |

The editor already cleans its own content. Use `sanitizeHtml` when you show saved HTML somewhere else, as in [rendering saved HTML](./security.html#rendering-saved-html-with-v-html).

```ts
const safeHtml = sanitizeHtml('<p>Hello</p><script>alert(1)</script>', {
    allowedTags: ['p'],
    allowedAttributes: {},
    allowRelativeUrls: true,
});
```

It runs in the browser only. On the server it returns an empty string.

## Props (`EditorProps`)

| Prop         | Type         | Default              | Description                                                                                |
| ------------ | ------------ | -------------------- | ------------------------------------------------------------------------------------------ |
| `modelValue` | `string`     | `''`                 | The HTML content. Use it with `v-model`.                                                   |
| `init`       | `EditorInit` | package defaults     | Your [options](./configuration.html). Reactive.                                            |
| `disabled`   | `boolean`    | `false`              | Turns the whole editor off.                                                                |
| `readonly`   | `boolean`    | `false`              | Stops changes, but reading, copying, preview and print still work.                         |
| `id`         | `string`     | —                    | The `id` of the text area.                                                                 |
| `name`       | `string`     | —                    | Adds a hidden form input with the current HTML, for normal form posts.                     |
| `ariaLabel`  | `string`     | `'Rich text editor'` | The label screen readers announce. In a template, write `aria-label`.                      |

```vue
<Editor
    id="message-body"
    v-model="content"
    name="body"
    aria-label="Message body"
    :init="editorConfig"
    :disabled="isDisabled"
/>
```

## Events (`EditorEmits`)

| Event               | Payload               | When it fires                                                     |
| ------------------- | --------------------- | ----------------------------------------------------------------- |
| `update:modelValue` | `string`              | The HTML changed. This is what `v-model` listens to.              |
| `click`             | `MouseEvent`          | The text area is clicked.                                         |
| `focus`             | `FocusEvent`          | The text area gets focus.                                         |
| `blur`              | `FocusEvent`          | The text area loses focus.                                        |
| `input`             | `InputEvent`          | The user types or deletes.                                        |
| `change`            | `string`              | On blur, if the HTML changed since the last time.                 |
| `keydown`           | `KeyboardEvent`       | A key is pressed in the editor.                                   |
| `paste`             | `ClipboardEvent`      | Something is pasted.                                              |
| `ready`             | `HTMLElement`         | The editor is on the page and ready to use.                       |
| `selection-change`  | `Selection`           | The caret or selection moves inside the editor.                   |
| `resize`            | `{ height: number }`  | The user drags the resize handle.                                 |
| `mention-search`    | `MentionSearchEvent`  | A mention search starts.                                          |
| `mention-select`    | `MentionSelectEvent`  | A mention is inserted.                                            |
| `mention-remove`    | `MentionRemoveEvent`  | A mention is removed.                                             |
| `merge-tag-select`  | `MergeTagSelectEvent` | A merge tag is inserted.                                          |
| `merge-tag-remove`  | `MergeTagRemoveEvent` | A merge tag is removed.                                           |
| `template-insert`   | `TemplateInsertEvent` | A template is inserted.                                           |
| `image-remove`      | `ImageDeleteInfo`     | An image is removed, after your delete handler succeeds.          |
| `image-upload-error` | `{ file: File; message: string }` | A pasted image could not be uploaded.                 |

```vue
<Editor
    v-model="content"
    @ready="handleReady"
    @change="saveDraft"
    @resize="({ height }) => console.log(height)"
    @image-remove="handleImageRemove"
    @image-upload-error="({ message }) => showToast(message)"
/>
```

::: tip After 1.3.0
`image-upload-error` is not in version 1.3.0. It arrives with the next release.
:::

## Exposed methods (`EditorInstance`)

Use a template ref when a button or other code outside the editor needs to control it.

```vue
<script setup lang="ts">
import { useTemplateRef } from 'vue';
import { Editor, type EditorInstance } from '@erag/text-editor-vue';

const editor = useTemplateRef<EditorInstance>('editor');

function insertGreeting(): void {
    editor.value?.focus();
    editor.value?.insertText('Hello ');
}
</script>

<template>
    <button type="button" @click="insertGreeting">Insert greeting</button>
    <Editor ref="editor" />
</template>
```

| Method              | Result                | Description                                            |
| ------------------- | --------------------- | ------------------------------------------------------ |
| `focus()`           | `void`                | Puts the caret in the editor.                          |
| `blur()`            | `void`                | Takes focus away.                                      |
| `getHtml()`         | `string`              | Returns the current HTML.                              |
| `setHtml(value)`    | `void`                | Replaces all content and updates `v-model`.            |
| `getText()`         | `string`              | Returns the text without HTML.                         |
| `clear()`           | `void`                | Empties the editor.                                    |
| `insertHtml(value)` | `void`                | Cleans the HTML and inserts it at the caret.           |
| `insertText(value)` | `void`                | Inserts plain text at the caret.                       |
| `selectAll()`       | `void`                | Selects everything.                                    |
| `undo()` / `redo()` | `void`                | Goes one step back or forward.                         |
| `openSourceCode()`  | `void`                | Opens the Source code dialog.                          |
| `openPreview()`     | `void`                | Opens the Preview dialog.                              |
| `getRootElement()`  | `HTMLElement \| null` | Returns the text area element.                         |

The Source code and Preview dialogs are described in [code, preview, and fullscreen](./code-and-preview.html).

### Controls for your own toolbar

These five are on the ref and in the `#controls` slot. The [headless guide](./headless.html) shows them in use and lists every command and dialog name.

| Method                        | Result                   | Description                                                   |
| ----------------------------- | ------------------------ | ------------------------------------------------------------- |
| `runCommand(command, value?)` | `void`                   | Runs a command, such as `bold` or `formatBlock` with `h2`.    |
| `openDialog(dialog)`          | `void`                   | Opens a built-in dialog, such as `link` or `table`.           |
| `isActive(command, value?)`   | `boolean`                | Whether a format is on at the caret.                          |
| `canRun(command)`             | `boolean`                | Whether a command can run now.                                |
| `getFormats()`                | `EditorSelectionFormats` | The block, font family and font size at the caret.            |

::: tip After 1.3.0
These methods and the `controls` slot are not in version 1.3.0. They arrive with the next release.
:::

## Slots

| Slot              | Props              | Use it for                                             |
| ----------------- | ------------------ | ------------------------------------------------------ |
| `controls`        | `EditorControls`   | Your own toolbar, above the content. See [headless mode](./headless.html). |
| `toolbar-start`   | —                  | Your content before the toolbar buttons.               |
| `toolbar-end`     | —                  | Your content after the toolbar buttons.                |
| `menubar-end`     | —                  | Your content at the end of the menubar.                |
| `statusbar-start` | —                  | Your content at the start of the status bar.           |
| `statusbar-end`   | —                  | Your content at the end of the status bar.             |
| `empty`           | —                  | What shows while the editor is empty.                  |
| `mention-item`    | `{ item, active }` | How one mention result looks.                          |
| `mention-loading` | `{ query }`        | What shows while mentions load.                        |
| `mention-empty`   | `{ query }`        | What shows when no mention matches.                    |
| `mention-error`   | `{ query, retry }` | What shows when the mention search fails.              |

Slots change how things look. The editor still handles the keyboard and the selection.

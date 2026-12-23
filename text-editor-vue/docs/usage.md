---
title: "Vue 3 Rich Text Editor Usage and v-model"
description: "Bind the Vue 3 rich text editor with v-model, choose toolbar buttons and menus, use readonly or disabled mode, and call methods with a template ref."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/usage.md
</div>


# Use the Vue 3 rich text editor component

This page covers the everyday tasks: bind content with `v-model`, choose the toolbar and menus, switch to readonly, and call editor methods.

The examples assume you import the stylesheet once in `main.ts`, as shown in [installation](./installation.html):

```ts
import '@erag/text-editor-vue/style.css';
```

## Bind content with v-model

Without `init`, you get the full default editor:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor } from '@erag/text-editor-vue';

const content = shallowRef('<p>Welcome to the <strong>editor</strong>!</p>');
</script>

<template>
    <Editor v-model="content" />
</template>
```

If you need to run code on each update, use the prop and event instead of `v-model`:

```vue
<Editor :model-value="content" @update:model-value="content = $event" />
```

- **No update loop:** when you assign a new value to `content`, the editor shows it and does not emit it back.
- **Cleaned on the way in:** the editor sanitizes the HTML before showing it. Your own value stays as it is until the next edit.
- **Server rendering:** the component renders on the server, but the content appears only after it mounts in the browser.
- **Plain HTML forms:** add a `name`, and the editor includes a hidden input with the current HTML.
- **Undo history:** assigning a new value to `content` starts a new undo history. To replace the content and keep undo, call [`setHtml()`](#call-editor-methods-with-a-template-ref).

To save the HTML in Laravel, follow the [Laravel and Inertia guide](./laravel-integration.html).

## Save when the user leaves the editor

`update:modelValue` fires on every change. `change` fires when the editor loses focus with new content, which suits saving a draft:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor } from '@erag/text-editor-vue';

const content = shallowRef('');

function saveDraft(html: string): void {
    localStorage.setItem('draft', html);
}
</script>

<template>
    <Editor v-model="content" @change="saveDraft" />
</template>
```

The [API reference](./api.html) lists every event.

## Customize the toolbar

Pass a string of button names to `toolbar`. Separate the names with spaces and the groups with `|`.

### Minimal toolbar

Good for comments, chat and short forms:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');
const init: EditorInit = {
    height: 220,
    minHeight: 160,
    menubar: false,
    statusbar: false,
    toolbar: 'bold italic underline | bullist numlist | link removeformat',
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

`minHeight` is 240 by default, so lower it when you want a shorter editor.

### Full toolbar

Start from this one and remove what you don't need:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');
const init: EditorInit = {
    height: 450,
    minHeight: 250,
    maxHeight: 800,
    placeholder: 'Type your story here...',
    toolbar:
        'undo redo | blocks fontfamily fontsize lineheight | ' +
        'bold italic underline strikethrough superscript subscript casechange | ' +
        'forecolor backcolor | alignment | ' +
        'bullist numlist checklist outdent indent | ' +
        'link image media table | hr removeformat | ' +
        'code preview fullscreen',
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

- `alignment` is one dropdown. For separate buttons, use `alignleft aligncenter alignright alignjustify`.
- Unknown names are ignored, so check the spelling if a button is missing.
- Groups that don't fit move behind a **More** button. You don't need to add it. On small screens the toolbar scrolls sideways instead.

What each button does is covered in [text formatting](./text-formatting.html) and [lists and indentation](./lists-and-indentation.html).

## Choose or hide the menubar

List the menus you want, or pass `false` to hide the menubar:

```vue
<!-- Only these menus -->
<Editor
    v-model="content"
    :init="{ menubar: ['file', 'edit', 'insert', 'format'] }"
/>

<!-- No menubar -->
<Editor v-model="content" :init="{ menubar: false }" />
```

Menus always appear in the built-in order, whatever order you list them in. All menu names are in [menubar customization](./menubar-customization.html).

## Build your own toolbar

To replace the built-in interface with your own buttons, use [headless mode](./headless.html). Set `headless: true` and add your controls in the `#controls` slot.

## Readonly and disabled modes

Use `readonly` when people should read the content, and `disabled` when the field is not available:

```vue
<Editor v-model="content" readonly />

<Editor v-model="content" disabled />
```

|                   | `readonly`                                                                                | `disabled`           |
| ----------------- | ----------------------------------------------------------------------------------------- | -------------------- |
| Editing           | Blocked                                                                                   | Blocked              |
| Toolbar and menus | Copy, preview, source code (view only), print, fullscreen, word count and help still work | All buttons are off  |
| Look              | Muted background                                                                          | The editor is dimmed |

`readonly: true` in `init` does the same as the `readonly` prop.

In both modes, `insertHtml()`, `insertText()`, `undo()` and `redo()` do nothing. `setHtml()` and `clear()` still change the content.

## Change options at runtime

The editor updates when `init` changes, so you can pass a `computed`:

```vue
<script setup lang="ts">
import { computed, shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');
const isCompact = shallowRef(false);

const init = computed<EditorInit>(() => ({
    height: isCompact.value ? 260 : 500,
    menubar: !isCompact.value,
    toolbar: isCompact.value ? 'bold italic link' : true,
}));
</script>

<template>
    <button type="button" @click="isCompact = !isCompact">
        Toggle compact mode
    </button>
    <Editor v-model="content" :init="init" />
</template>
```

::: tip Keep changing options out of the template
Don't build `init` from changing values inside the template. It becomes a new object on every render, which resets a height the user dragged and closes an open mention or merge tag list. Use a constant or a `computed`.
:::

Every option is in the [configuration reference](./configuration.html).

## Call editor methods with a template ref

Use a template ref when a button outside the editor needs to change or read the content:

```vue
<script setup lang="ts">
import { shallowRef, useTemplateRef } from 'vue';
import { Editor, type EditorInstance } from '@erag/text-editor-vue';

const content = shallowRef('<p>Thanks for your message.</p>');
const editor = useTemplateRef<EditorInstance>('editor');

function insertSignature(): void {
    editor.value?.insertHtml(
        '<p>Best regards,<br><strong>The Support Team</strong></p>',
    );
}

function clearEditor(): void {
    editor.value?.clear();
}

function logHtml(): void {
    console.log(editor.value?.getHtml());
}
</script>

<template>
    <button type="button" @click="insertSignature">Insert signature</button>
    <button type="button" @click="clearEditor">Clear</button>
    <button type="button" @click="logHtml">Log HTML</button>

    <Editor ref="editor" v-model="content" />
</template>
```

### Editor methods

| Method             | What it does                                                                            |
| ------------------ | --------------------------------------------------------------------------------------- |
| `focus()`          | Focuses the content area.                                                               |
| `blur()`           | Removes focus from the content area.                                                    |
| `getHtml()`        | Returns the current HTML, the same string `v-model` gets.                               |
| `setHtml(html)`    | Sanitizes the HTML and replaces the content with it.                                    |
| `getText()`        | Returns the plain text without tags.                                                    |
| `clear()`          | Removes all content.                                                                    |
| `insertHtml(html)` | Sanitizes the HTML and inserts it at the caret, or at the end if there is no caret yet. |
| `insertText(text)` | Inserts plain text at the same place. Leading and trailing spaces are kept.             |
| `selectAll()`      | Selects all the content.                                                                |
| `undo()`           | Goes back one step.                                                                     |
| `redo()`           | Goes forward one step.                                                                  |
| `openSourceCode()` | Opens the source code dialog.                                                           |
| `openPreview()`    | Opens the preview dialog.                                                               |
| `getRootElement()` | Returns the editable element, or `null` before the editor is mounted.                   |

`insertHtml()` and `insertText()` replace the selected content if there is a selection.

The ref also has the [headless mode](./headless.html) functions, such as `runCommand()`. Prop, event and method types are on the [TypeScript types](./types.html) page.

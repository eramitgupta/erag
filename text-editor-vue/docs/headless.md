---
title: "Headless Vue 3 Rich Text Editor"
description: "Use @erag/text-editor-vue in headless mode: hide the built-in toolbar and frame, then build your own Vue 3 toolbar with typed commands and live state."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/headless.md
</div>


# Headless mode: build your own editor UI

Headless mode gives you the editor without its interface. The menubar, toolbar, status bar, border and padding are gone. You write the buttons, and the editor does the editing: formatting, undo history, paste cleanup, tables, mentions and `v-model`.

Use it when the editor has to match your own design system, or when you only need a few buttons. You can [try a live headless editor](./examples.html#headless-editor-with-your-own-toolbar) first.

::: tip Version 1.4.0
Headless mode needs version 1.4.0 or newer. Check your version with `npm ls @erag/text-editor-vue`.
:::

## Quick start

Set `headless: true` and put your buttons in the `#controls` slot. The slot sits above the content and gives you everything a toolbar needs.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Hello <strong>world</strong></p>');

const init: EditorInit = {
    headless: true,
    placeholder: 'Write something...',
};
</script>

<template>
    <div class="my-editor">
        <Editor v-model="content" :init="init">
            <template #controls="{ runCommand, isActive, canRun }">
                <div class="my-toolbar" role="toolbar" aria-label="Formatting">
                    <button
                        type="button"
                        :aria-pressed="isActive('bold')"
                        :disabled="!canRun('bold')"
                        @mousedown.prevent
                        @click="runCommand('bold')"
                    >
                        Bold
                    </button>
                    <button
                        type="button"
                        :disabled="!canRun('undo')"
                        @mousedown.prevent
                        @click="runCommand('undo')"
                    >
                        Undo
                    </button>
                </div>
            </template>
        </Editor>
    </div>
</template>

<style>
.my-editor {
    border: 1px solid #d4d4d8;
    border-radius: 8px;
}

.my-editor:focus-within {
    border-color: #0f766e;
}

.my-editor .erag-editor__content {
    min-height: 160px;
    padding: 16px;
}

.my-toolbar {
    display: flex;
    gap: 4px;
    padding: 8px;
    border-bottom: 1px solid #d4d4d8;
}

.my-toolbar [aria-pressed='true'] {
    background: #ccfbf1;
}
</style>
```

Two things to remember:

- **Keep `@mousedown.prevent` on every button.** It stops the click from taking focus away from the text.
- **Keep importing `style.css`.** Dialogs, menus, tables and mentions still use it.

## What headless mode changes

`headless: true` only changes the starting values. Anything you set yourself in `init` still wins.

| Option      | Normal default | Headless default |
| ----------- | -------------- | ---------------- |
| `menubar`   | `true`         | `false`          |
| `toolbar`   | `true`         | `false`          |
| `statusbar` | `true`         | `false`          |
| `resize`    | `true`         | `false`          |
| `height`    | `420`          | `'auto'`         |
| `minHeight` | `240`          | `0`              |

The border, background, focus ring and content padding are removed too, and the text uses the font and color of your page.

For example, this keeps the word count and hides everything else:

```ts
const init: EditorInit = {
    headless: true,
    statusbar: true,
};
```

These keep working without any extra code:

- Keyboard shortcuts such as `Ctrl/Cmd+B`, `Ctrl/Cmd+K` and `Ctrl/Cmd+Z`.
- [Mentions](./mentions.html) and [merge tags](./merge-tags.html) while typing.
- The table right-click menu, image resizing and image paste.
- Every built-in dialog, opened with `openDialog()`.
- `v-model`, events, `disabled`, `readonly` and server-side rendering.

## Toolbar controls

The `#controls` slot gives you five functions. The same five are on the component ref, so you can use them outside the editor too.

| Function                       | What it does                                                              |
| ------------------------------ | ------------------------------------------------------------------------- |
| `runCommand(command, value?)`  | Runs a command on the current selection.                                  |
| `isActive(command, value?)`    | `true` when the format is on at the caret. Use it to highlight a button.  |
| `canRun(command)`              | `false` when the command cannot run now. Use it to disable a button.      |
| `openDialog(dialog)`           | Opens a built-in dialog, such as the link or table dialog.                |
| `getFormats()`                 | Returns the block, font family and font size at the caret.                |

In a template, `isActive`, `canRun` and `getFormats` update on their own as the caret moves.

`canRun` returns `false` when the editor is disabled or read-only, when there is nothing to undo or redo, and when a table command is used outside a table.

## A full custom toolbar

This toolbar has headings, inline formats, lists, a link button and history. Copy it and swap in your own button component.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorCommandName,
    type EditorInit,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

interface ToolbarButton {
    command: EditorCommandName;
    label: string;
}

const content = shallowRef('');
const init: EditorInit = { headless: true };

const buttons: ToolbarButton[] = [
    { command: 'bold', label: 'Bold' },
    { command: 'italic', label: 'Italic' },
    { command: 'underline', label: 'Underline' },
    { command: 'inlineCode', label: 'Code' },
    { command: 'bullist', label: 'Bullet list' },
    { command: 'numlist', label: 'Numbered list' },
    { command: 'checklist', label: 'Checklist' },
];

const blocks = [
    { value: 'p', label: 'Paragraph' },
    { value: 'h2', label: 'Heading 2' },
    { value: 'h3', label: 'Heading 3' },
    { value: 'blockquote', label: 'Quote' },
];
</script>

<template>
    <Editor v-model="content" :init="init" aria-label="Article body">
        <template
            #controls="{ runCommand, isActive, canRun, openDialog, getFormats }"
        >
            <div role="toolbar" aria-label="Formatting">
                <select
                    aria-label="Text style"
                    :value="getFormats().blocks"
                    :disabled="!canRun('formatBlock')"
                    @change="
                        runCommand(
                            'formatBlock',
                            ($event.target as HTMLSelectElement).value,
                        )
                    "
                >
                    <option
                        v-for="block in blocks"
                        :key="block.value"
                        :value="block.value"
                    >
                        {{ block.label }}
                    </option>
                </select>

                <button
                    v-for="button in buttons"
                    :key="button.command"
                    type="button"
                    :aria-pressed="isActive(button.command)"
                    :disabled="!canRun(button.command)"
                    @mousedown.prevent
                    @click="runCommand(button.command)"
                >
                    {{ button.label }}
                </button>

                <button
                    type="button"
                    @mousedown.prevent
                    @click="openDialog('link')"
                >
                    Link
                </button>
                <button
                    type="button"
                    :disabled="!canRun('undo')"
                    @mousedown.prevent
                    @click="runCommand('undo')"
                >
                    Undo
                </button>
                <button
                    type="button"
                    :disabled="!canRun('redo')"
                    @mousedown.prevent
                    @click="runCommand('redo')"
                >
                    Redo
                </button>
            </div>
        </template>
    </Editor>
</template>
```

To check a heading button instead of a dropdown, pass the value: `isActive('formatBlock', 'h2')`. To turn a heading back into normal text, run `runCommand('formatBlock', 'p')`.

## Put the toolbar anywhere on the page

Your buttons do not have to sit inside the editor. Take a template ref and call the same functions from anywhere, such as a page header or a floating bar.

```vue
<script setup lang="ts">
import { shallowRef, useTemplateRef } from 'vue';
import { Editor, type EditorInstance } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');
const editor = useTemplateRef<EditorInstance>('editor');
</script>

<template>
    <header>
        <button
            type="button"
            :aria-pressed="editor?.isActive('bold') ?? false"
            @mousedown.prevent
            @click="editor?.runCommand('bold')"
        >
            Bold
        </button>
    </header>

    <Editor ref="editor" v-model="content" :init="{ headless: true }" />
</template>
```

The ref also has `focus()`, `insertHtml()`, `getText()` and the other methods in the [API reference](./api.html#exposed-methods-editorinstance).

## Commands

Command names are typed as `EditorCommandName`, so your editor suggests them and catches typos.

### Text and paragraphs

| Command                                                             | Value                                                                |
| ------------------------------------------------------------------- | -------------------------------------------------------------------- |
| `bold`, `italic`, `underline`, `strikethrough`                      | —                                                                    |
| `superscript`, `subscript`, `inlineCode`                            | —                                                                    |
| `formatBlock`                                                       | `p`, `h1` to `h6`, `pre` or `blockquote`                             |
| `fontfamily`, `fontsize`                                            | A CSS value, such as `Georgia` or `14pt`. An empty value removes it. |
| `forecolor`, `backcolor`                                            | A CSS color. An empty value removes it.                              |
| `lineheight`                                                        | A CSS line height, such as `1.5`. An empty value removes it.         |
| `changeCase`                                                        | `lowercase`, `uppercase` or `titlecase`                              |
| `alignleft`, `aligncenter`, `alignright`, `alignjustify`            | —                                                                    |
| `indent`, `outdent`                                                 | —                                                                    |
| `bullist`                                                           | Optional marker: `disc`, `circle` or `square`                        |
| `numlist`                                                           | Optional marker, such as `decimal`, `lower-alpha` or `lower-roman`   |
| `checklist`                                                         | —                                                                    |
| `removeformat`                                                      | —                                                                    |

### Insert

| Command          | Value                                                              |
| ---------------- | ------------------------------------------------------------------ |
| `hr`, `anchor`   | —                                                                  |
| `imageUpload`    | —. Opens the inline [image upload](./image-upload.html) card.      |
| `dateTime`       | A position in the **Insert → Date/time** menu, starting at `0`.    |
| `insertMergeTag` | The merge tag value, such as <code v-pre>{{client.name}}</code>.   |

### Tables

These run only while the caret is in a table: `rowBefore`, `rowAfter`, `deleteRow`, `columnBefore`, `columnAfter`, `deleteColumn`, `mergeCells`, `splitCell` and `deleteTable`.

### Editor

`undo`, `redo`, `cut`, `copy`, `paste`, `pasteText`, `selectall`, `fullscreen`, `print` and `wordCount`.

`paste` and `pasteText` need clipboard permission from the browser and insert plain text. `Ctrl/Cmd+V` always works and keeps the formatting.

## Built-in dialogs

You do not have to rebuild the harder parts. Open the editor's own dialogs from your buttons:

```ts
openDialog('link');
openDialog('table');
openDialog('forecolor');
```

| Group  | Dialog names                                                                     |
| ------ | -------------------------------------------------------------------------------- |
| Insert | `link`, `media`, `table`, `special-character`, `emoji`, `templates`              |
| Color  | `forecolor`, `backcolor`                                                         |
| Table  | `table-properties`, `cell-properties`                                            |
| Tools  | `source`, `preview`, `find-replace`, `word-count`, `shortcuts`, `about`          |

Want your own link popup instead? Collect the values in your own form, then insert the HTML at the saved caret position with `editor.value?.insertHtml('<a href="https://example.com">Example</a>')`.

## Style the content

Headless mode adds no padding, border or focus style, so nothing gets in the way of yours.

- **Frame:** wrap `<Editor>` in your own element and style that. A class on `<Editor>` itself is ignored.
- **Text area:** style `.erag-editor__content`, or pass your own class names with [`contentClass`](./configuration.html#layout-and-behavior).
- **Focus:** show a clear focus style with `:focus-within`. Keyboard users need it.

With Tailwind CSS, for example:

```ts
const init: EditorInit = {
    headless: true,
    contentClass: 'p-4 text-base',
    contentStyle: 'min-height: 10rem',
};
```

Dialogs, menus and chips keep their built-in look. Change their colors with the [`--erag-` CSS variables](./css-customization.html).

## Keep some of the built-in toolbar

Headless is not all or nothing. You can keep the normal frame and still add your own buttons:

- The `#controls` slot also works without `headless`. It shows below the built-in toolbar.
- `toolbar: 'bold italic | link'` keeps a short built-in toolbar. See [basic usage](./usage.html).
- The `toolbar-start` and `toolbar-end` slots add a button next to the built-in ones. See the [slots table](./api.html#slots).

## Common problems

**The selection is lost when I click my button.** Add `@mousedown.prevent` to the button.

**My button never looks active.** Call `isActive()` in the template or in a `computed`, not once in `setup`. For blocks, fonts and font sizes, pass the value too.

**The editor looks empty and I cannot see where to click.** There is no border or padding yet. Give `.erag-editor__content` a `min-height` and some `padding`.

**The dialogs have no styles.** Import `@erag/text-editor-vue/style.css`.

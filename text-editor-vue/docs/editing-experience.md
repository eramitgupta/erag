---
title: "Vue 3 Editor Shortcuts, Undo, Paste, Resize and Print"
description: "See how undo, paste, keyboard shortcuts, the responsive toolbar, word count, resizing and printing work in the Vue 3 editor, and which options change them."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/editing-experience.md
</div>


# Vue 3 editor shortcuts, undo, paste and layout

This page covers what people do in the editor every day, and what you can change: undo, paste, keyboard shortcuts, the toolbar on narrow screens, the status bar, resizing and printing. Everything here works without setup.

## Undo and redo

Users can undo with the toolbar buttons, the **Edit** menu or `Ctrl+Z` / `Cmd+Z`. From your own code, call `undo()` and `redo()` on a template ref:

```vue
<script setup lang="ts">
import { shallowRef, useTemplateRef } from 'vue';
import { Editor, type EditorInstance } from '@erag/text-editor-vue';

const content = shallowRef('<p>Draft</p>');
const editor = useTemplateRef<EditorInstance>('editor');
</script>

<template>
    <button type="button" @click="editor?.undo()">Undo</button>
    <button type="button" @click="editor?.redo()">Redo</button>
    <Editor ref="editor" v-model="content" />
</template>
```

Good to know:

- The editor keeps its own history of the last 100 states. Typing, formatting, dialogs, tables and `setHtml()` calls can all be undone.
- Quick typing counts as one step. A pause of a second starts a new one.
- Setting `v-model` to new HTML from your code clears the history. Call `setHtml()` instead if the user should be able to undo the change.

## Copy, cut and paste

Pasting with `Ctrl+V` / `Cmd+V` keeps useful formatting and drops the styling of the page it came from:

| Kept                                                    | Removed                                           |
| ------------------------------------------------------- | ------------------------------------------------- |
| Headings, lists, links, images and tables               | Tags and attributes the sanitizer does not allow  |
| Bold, italic, underline, alignment, list style, indents | Page fonts, font sizes and spacing                |
| Text and background colors                              | Near-black text color, white or clear backgrounds |
| Sizes of images, videos, embeds and tables              | IDs, comments and the page's own classes          |

Plain text keeps its line breaks as `<br>`. The sanitizer runs while `sanitize` is on, which is the default.

Pasted image files are uploaded when `pasteImages` and `automaticUploads` are on (the default) and you have set up an uploader. See [image uploads](./image-upload.html).

The **Edit** menu also has **Cut**, **Copy**, **Paste** and **Paste as plain text**. Two things to know:

- **Edit → Paste** needs the browser's clipboard permission and inserts plain text. It keeps formatting only for content copied or cut with the editor's own **Edit** menu. For formatted content from elsewhere, use `Ctrl+V` / `Cmd+V`.
- **Cut** and **Copy** do nothing until some text in the editor is selected.

## Keyboard shortcuts

| Action           | Windows and Linux         | macOS                   |
| ---------------- | ------------------------- | ----------------------- |
| Bold             | `Ctrl+B`                  | `Cmd+B`                 |
| Italic           | `Ctrl+I`                  | `Cmd+I`                 |
| Underline        | `Ctrl+U`                  | `Cmd+U`                 |
| Strikethrough    | `Ctrl+Shift+X`            | `Cmd+Shift+X`           |
| Link dialog      | `Ctrl+K`                  | `Cmd+K`                 |
| Undo             | `Ctrl+Z`                  | `Cmd+Z`                 |
| Redo             | `Ctrl+Y` / `Ctrl+Shift+Z` | `Cmd+Y` / `Cmd+Shift+Z` |
| Find and replace | `Ctrl+F`                  | `Cmd+F`                 |
| Preview          | `Ctrl+Shift+P`            | `Cmd+Shift+P`           |
| Shortcut help    | `Alt+0`                   | `Option+0`              |

Shortcuts work while the editor has focus. They are off when the editor is `readonly` or `disabled`.

On some Mac keyboard layouts `Option+0` types a character instead. **Help → Shortcuts** opens the same list.

### Enter and Tab

- `Enter` starts a new paragraph. At the end of a heading, quote or preformatted block, the next block is a normal paragraph.
- `Enter` in an empty list item leaves the list, or moves up a level in a nested list.
- `Enter` in a table cell adds a line break.
- `Tab` and `Shift+Tab` move between [table cells](./table-editor.html). They do not indent text or list items; use the [indent buttons](./lists-and-indentation.html#indent-and-outdent).
- In an open mention or merge-tag list, use the arrow keys, `Home` and `End` to move, `Enter` or `Tab` to insert, and `Escape` to close.

## Responsive toolbar and menus

The toolbar adapts to the width of the editor, not only the window. Groups that do not fit move behind a **More** (`…`) button:

- **More** opens a second toolbar row below the first. It stays open until the user clicks **More** again.
- The open or closed state survives a page reload. It is saved in `localStorage` under `erag-editor:toolbar-more-open`.
- Whole groups move, never single buttons. Put the most used groups first, and keep each group small.

In a window 680px wide or less, there is no **More** button: the toolbar and the menubar scroll sideways and show every item.

```ts
import type { EditorInit } from '@erag/text-editor-vue';

const editorConfig: EditorInit = {
    toolbar: 'bold italic underline | bullist numlist | link image | undo redo',
};
```

For the menus, see [menubar options](./menubar-customization.html). To change how the bars look, see [CSS customization](./css-customization.html). To hide them all and build your own interface, use [headless mode](./headless.html).

## Status bar and word count

The status bar shows:

- the element path at the caret, such as `ul > li`
- the word and character count of the document
- a help text you can change with `helpShortcutText`
- the resize handle, when `resize` is on

**Tools → Word count** opens a table with words, characters, and characters without spaces, for the document and for the selected text. The document totals match the status bar.

```ts
import type { EditorInit } from '@erag/text-editor-vue';

const editorConfig: EditorInit = {
    statusbar: true,
    helpShortcutText: 'Press Alt+0 for keyboard shortcuts',
};
```

Set `statusbar: false` to hide it.

## Editor height and resizing

Users can drag the handle in the status bar to change the height. Listen to `resize` if you want to save it:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');
const editorConfig: EditorInit = {
    height: 420,
    minHeight: 240,
    maxHeight: 720,
    resize: true,
};

function handleResize({ height }: { height: number }): void {
    console.log('Editor height:', height);
}
</script>

<template>
    <Editor v-model="content" :init="editorConfig" @resize="handleResize" />
</template>
```

| Option      | Default  | What it does                       |
| ----------- | -------- | ---------------------------------- |
| `height`    | `420`    | Starting height                    |
| `minHeight` | `240`    | Smallest height                    |
| `maxHeight` | no limit | Largest height                     |
| `resize`    | `true`   | Shows the handle in the status bar |

- Numbers are pixels. CSS lengths such as `'50vh'` also work, but use numbers for `minHeight` and `maxHeight` when `resize` is on: the drag limits are read as pixels.
- The handle is part of the status bar, so `statusbar: false` hides it too.
- `resize` fires many times during a drag. Debounce it before you save.
- Changing the `init` object puts the height back to `height`.

## Print only the editor content

**File → Print** prints the content without your page or the editor's buttons. It also works in a `readonly` editor. The [preview dialog](./code-and-preview.html) has a **Print** button too.

The printout uses the editor's font, text size, line height and text color. Paper size, headers and footers come from the browser's print dialog.

Printing always cleans the content with the package's default allowed tags. If you added your own tags with `allowedTags`, their text is printed but the tags are not.

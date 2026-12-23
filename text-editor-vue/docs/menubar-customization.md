---
title: "Customize the Vue 3 Editor Menubar: Menus and Options"
description: "Choose which menus the Vue 3 editor menubar shows, remove single menu items with plugins, hide the bar, or switch it on and off with a computed init object."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/menubar-customization.md
</div>


# Customize the menubar in the Vue 3 editor

The menubar is the row of menus above the toolbar: File, Edit, View, Insert, Format, Tools, Table and Help, plus Merge tag and Templates when you set them up. Use the `menubar` option to show all of them, only some, or none.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    menubar: ['edit', 'insert', 'format'],
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

## Show, choose or hide menus

| `menubar` value                | Result           |
| ------------------------------ | ---------------- |
| `true` (default)               | Every menu       |
| `['edit', 'insert', 'format']` | Only these menus |
| `false`                        | No menubar       |

- The menus always appear in the built-in order, whatever order you list them in.
- To hide the bar, use `false`. An empty array leaves an empty bar.
- To hide the menubar, toolbar and status bar together and build your own interface, use [headless mode](./headless.html).

## All menus and their items

| Menu      | Keyword        | Items                                                                                                                                               |
| --------- | -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| File      | `'file'`       | Preview, Print                                                                                                                                      |
| Edit      | `'edit'`       | Undo, Redo, Cut, Copy, Paste, Paste as plain text, Find and replace                                                                                 |
| View      | `'view'`       | Source code, Preview, Fullscreen                                                                                                                    |
| Insert    | `'insert'`     | Image, Link, Media, Table, Checklist, Special character, Emoji, Horizontal line, Anchor, Date/time                                                  |
| Merge tag | `'merge-tags'` | No dropdown: opens the merge tag sidebar                                                                                                            |
| Templates | `'templates'`  | No dropdown: opens the template picker                                                                                                              |
| Format    | `'format'`     | Bold, Italic, Underline, Strikethrough, Superscript, Subscript, Inline code, Change case, Formats, Blocks, Alignment, Line height, Clear formatting |
| Tools     | `'tools'`      | Source code, Word count                                                                                                                             |
| Table     | `'table'`      | Insert table, Table properties, Delete table, Cell, Row, Column                                                                                     |
| Help      | `'help'`       | Shortcuts, About                                                                                                                                    |

Good to know:

- **Merge tag** and **Templates** appear only when you have configured [merge tags](./merge-tags.html) or [templates](./templates.html) with at least one item.
- Table items other than **Insert table** are disabled until the caret is in a table.
- In a `readonly` editor, only items that do not change the content work, such as **Preview**, **Print**, **Copy** and **Word count**.
- There is no **Select all** item. Users press `Ctrl+A` / `Cmd+A`; your code can call the `selectAll()` method.

Each feature has its own page: [text formatting](./text-formatting.html), [links and anchors](./links-and-anchors.html), [media](./media-and-embeds.html), [tables](./table-editor.html), [special characters and emoji](./special-characters.html), [dividers and dates](./horizontal-rules-and-datetime.html), [find and replace](./find-and-replace.html), and [source code and preview](./code-and-preview.html).

## Remove single menu items

Some items belong to a plugin. All plugins are on by default. Pass your own `plugins` list and the items of the plugins you leave out disappear from the menus and the toolbar.

```ts
import type { EditorInit } from '@erag/text-editor-vue';

// Insert shows only Image, Link and Checklist.
const editorConfig: EditorInit = {
    menubar: ['edit', 'insert', 'format'],
    plugins: ['image', 'link', 'lists'],
};
```

| Plugin              | Menu items it controls                  |
| ------------------- | --------------------------------------- |
| `image`             | Insert → Image                          |
| `link`              | Insert → Link                           |
| `media`             | Insert → Media                          |
| `table`             | Insert → Table, Table → Insert table    |
| `lists`             | Insert → Checklist                      |
| `special-character` | Insert → Special character              |
| `emoji`             | Insert → Emoji                          |
| `horizontal-rule`   | Insert → Horizontal line                |
| `anchor`            | Insert → Anchor                         |
| `date-time`         | Insert → Date/time                      |
| `find-replace`      | Edit → Find and replace                 |
| `code`              | View → Source code, Tools → Source code |
| `preview`           | File → Preview, View → Preview          |
| `fullscreen`        | View → Fullscreen                       |
| `merge-tags`        | Merge tag                               |
| `templates`         | Templates                               |

Other items, such as **Print** or **Bold**, have no plugin. You can only hide them with their whole menu.

## Toggle the menubar from your app

Build `init` with `computed`, and the menubar follows your state:

```vue
<script setup lang="ts">
import { computed, shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const showMenubar = shallowRef(true);
const content = shallowRef('');

const editorConfig = computed<EditorInit>(() => ({
    menubar: showMenubar.value,
    toolbar: 'bold italic | bullist numlist | link image',
}));
</script>

<template>
    <label>
        <input v-model="showMenubar" type="checkbox" />
        Show menubar
    </label>

    <Editor v-model="content" :init="editorConfig" />
</template>
```

[Using the Editor component](./usage.html) applies the same pattern to other options.

## Add your own content to the menubar

The `menubar-end` slot puts your content at the end of the bar:

```vue
<Editor v-model="content" :init="editorConfig">
    <template #menubar-end>
        <span>Draft saved</span>
    </template>
</Editor>
```

## Keyboard navigation in menus

| Key                              | What it does                                                   |
| -------------------------------- | -------------------------------------------------------------- |
| `Enter` or `Space` on a menu     | Opens or closes it. Press `Tab` to move into the open menu     |
| `ArrowUp` / `ArrowDown`          | Moves between items                                            |
| `Home` / `End`                   | Jumps to the first or last item                                |
| `ArrowRight`, `Enter` or `Space` | Opens a submenu and moves into it                              |
| `ArrowLeft` or `Escape`          | In a submenu, goes back to the item that opened it             |
| `Escape`                         | In a top-level menu, closes it and returns focus to its button |

## Menubar on small screens

The menubar wraps onto more lines when the editor is narrow. In a window 680px wide or less, it stays on one line and scrolls sideways. See [responsive toolbar and menus](./editing-experience.html#responsive-toolbar-and-menus).

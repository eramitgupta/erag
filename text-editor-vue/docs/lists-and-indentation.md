---
title: "Lists and Checklists in Vue 3 Editor"
description: "Give Vue 3 users styled bullet and number lists, checklists that keep their state in v-model HTML, nested items, and indent controls set via :init."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/lists-and-indentation.md
</div>


# Lists, Checklists and Indentation in Vue 3

With `@erag/text-editor-vue`, list controls are toolbar keywords passed through `:init`. They give Vue 3 users bulleted and numbered lists with marker styles, checklists, nesting, and indent and outdent. Because checkbox state is written into the markup, the HTML in your `v-model` ref keeps track of which items are checked.

Headings, fonts, colors, and alignment live on a separate page: [text formatting](./text-formatting.html).

---

## Toolbar Configuration

Add list and indentation controls to your `init.toolbar`:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('<ul><li>First item</li></ul>');

const editorConfig: EditorInit = {
    toolbar:
        'undo redo | blocks | bullist numlist checklist outdent indent | removeformat',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

---

## Detailed Controls

| Control Name        | Toolbar Keyword | Result                                    | Shortcut                  |
| :------------------ | :-------------- | :---------------------------------------- | :------------------------ |
| **Bulleted List**   | `bullist`       | `<ul><li>Item</li></ul>` with style menu  | Standard toolbar click    |
| **Numbered List**   | `numlist`       | `<ol><li>Item</li></ol>` with style menu  | Standard toolbar click    |
| **Checklist**       | `checklist`     | Interactive checkbox list                 | Standard toolbar click    |
| **Increase Indent** | `indent`        | Indents current line or list item depth   | `Tab` (inside list item)  |
| **Decrease Indent** | `outdent`       | Decreases indentation depth or exits list | `Shift+Tab` (inside list) |

The Decrease Indent and Increase Indent buttons use matching filled format-indent icons. The arrow points left for decrease and right for increase.

In a table cell, `Tab` and `Shift+Tab` move between cells rather than changing indentation, as described in the [table editor](./table-editor.html) guide.

---

## Bulleted and numbered style groups

`bullist` and `numlist` are separate dropdown controls and keep their own list icon. Each dropdown presents a visual preview grid:

- **Bulleted list:** default, circle, disc, and square markers.
- **Numbered list:** decimal, lower alpha, lower Greek, lower Roman, upper alpha, and upper Roman markers.

Selecting a preview creates or updates the current list and applies its `list-style-type`. Arrow keys navigate the preview grid, `Home` and `End` jump to the first or last style, and `Escape` closes it.

When the caret is already in that kind of list, the dropdown also shows **Remove list**. It turns the selected list items back into paragraphs. The option is not shown in a bulleted list's Numbered dropdown, or the other way round.

---

## Interactive checklists

Add `checklist` to the toolbar and keep the `lists` plugin enabled. The same action is also available through **Insert → Checklist**.

- Clicking the command converts the current unordered list into a checklist.
- Clicking it again inside an active checklist turns only the selected items back into paragraphs. Other items stay in the checklist and keep their ticks.
- It works on the whole selection, including **Ctrl+A** / **Cmd+A**.
- Every item contains a native checkbox whose checked state is persisted in the editor HTML.
- `Enter` after a non-empty item creates the next checklist item.
- `Enter` on an empty checklist item exits the list and creates a paragraph.
- Checkboxes are non-interactive in disabled and readonly editors.

Checklist HTML uses package-specific data attributes:

```html
<ul data-erag-checklist="true">
    <li data-erag-checklist-item="true">
        <input
            type="checkbox"
            data-erag-checklist-checkbox="true"
            contenteditable="false"
        />
        Prepare release notes
    </li>
</ul>
```

---

## Tailwind CSS Reset Fix

In projects using Tailwind CSS or CSS resets (such as Tailwind Preflight), standard browser `ul` list discs and `ol` numbers are often stripped globally by reset rules (`list-style: none`).

`@erag/text-editor-vue` solves this issue out of the box by applying package-scoped styles inside `.erag-editor__content`. This guarantees that lists and nested levels render cleanly inside the editor without requiring global application CSS modifications.

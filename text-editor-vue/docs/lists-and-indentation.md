---
title: "Vue 3 Editor Lists: Bullets, Numbers and Checklists"
description: "Add bulleted and numbered lists, marker styles, checklists that save their ticks, nested items and indent buttons to the Vue 3 editor with toolbar keywords."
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


# Lists, checklists and indentation in Vue 3

The editor has bulleted lists, numbered lists, checklists and indent buttons. All of them are in the default toolbar. To pick only some, use these keywords:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('<ul><li>First item</li></ul>');

const editorConfig: EditorInit = {
    toolbar: 'undo redo | bullist numlist checklist | outdent indent',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

| Keyword     | Button           | What it does                                  |
| ----------- | ---------------- | --------------------------------------------- |
| `bullist`   | Bulleted list    | Opens a menu of bullet styles                 |
| `numlist`   | Numbered list    | Opens a menu of number styles                 |
| `checklist` | Insert checklist | Turns the selection into a checklist, or back |
| `outdent`   | Decrease indent  | Moves the text or list item out one level     |
| `indent`    | Increase indent  | Moves the text or list item in one level      |

The menubar has only **Insert → Checklist**. Bulleted lists, numbered lists and indents have no menu item, so keep them in the toolbar if your users need them.

## Bulleted and numbered lists

Pick a style to start a list or restyle the current one:

- **Bulleted:** default, circle, disc, square
- **Numbered:** decimal, lower alpha, lower Greek, lower Roman, upper alpha, upper Roman

The style is saved in the HTML as `list-style-type`. Picking a number style in a bulleted list turns it into a numbered list, and the other way round.

When the caret is already in that kind of list, the menu also shows **Remove list**. It turns the selected items back into paragraphs and leaves the other items in the list.

In the style menu, the arrow keys, `Home` and `End` move between styles, and `Escape` closes it.

## Checklists

A checklist is a list with checkboxes. Users tick items in the editor, and each tick is saved in your `v-model` HTML.

- Click **Insert checklist** to turn the selected paragraphs or list into a checklist.
- Click it again to turn only the selected items back into paragraphs. The other items keep their ticks.
- `Enter` adds a new item below. `Enter` on an empty item ends the checklist.
- Ticks cannot be changed in a `readonly` or `disabled` editor.

The checklist belongs to the `lists` plugin, which is on by default. If you pass your own `plugins` list, include `'lists'` or the button and menu item disappear. The other list buttons do not need a plugin.

The saved HTML looks like this. A ticked item has the `checked` attribute:

```html
<ul data-erag-checklist="true">
    <li data-erag-checklist-item="true">
        <input
            type="checkbox"
            data-erag-checklist-checkbox="true"
            contenteditable="false"
            checked
        />
        Prepare release notes
    </li>
</ul>
```

If you sanitize HTML on your server, allow the `input` tag and these attributes, or the checkboxes are lost.

## Indent and outdent

- **In a list**, Increase indent nests the item under the one above it, so the first item cannot be indented. Decrease indent moves it up a level, or out of the list from the top level.
- **In other text**, each click adds or removes 40px of margin.

`Tab` does not indent. In a [table](./table-editor.html) it moves to the next cell.

## Show lists on your page with Tailwind CSS

Tailwind's Preflight and other CSS resets remove bullets and numbers. Inside the editor, the package's own styles bring them back, so you don't need to do anything.

Those styles do not apply to the page where you show the saved HTML. Add your own there:

```css
.article ul {
    list-style: disc;
    padding-left: 1.75em;
}

.article ol {
    list-style: decimal;
    padding-left: 1.75em;
}

.article ul[data-erag-checklist='true'] {
    list-style: none;
    padding-left: 0;
}
```

A marker style the user picked still wins, because it is saved on the list itself.

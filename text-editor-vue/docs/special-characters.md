---
title: "Special Characters and Emoji in the Vue 3 Editor"
description: "Insert currency signs, math symbols, arrows, Greek letters, and emoji in the Vue 3 rich text editor, search them by name, and turn each picker on or off."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/special-characters.md
</div>


# Special characters and emoji in the Vue 3 editor

Insert symbols that are hard to type, such as `€`, `©`, `≠`, or `→`, and common emoji. Both pickers are in the **Insert** menu and are on by default, so there is nothing to set up.

- **Insert → Special character** opens the symbol picker.
- **Insert → Emoji** opens the emoji picker.

Click a symbol to insert it at the caret and close the picker. It is saved as normal text in your `v-model` HTML.

## Turn the pickers on or off

Each picker is a plugin: `special-character` and `emoji`. All plugins are on by default. If you set your own `plugins` list, include the ones you want:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');

const editorConfig: EditorInit = {
    plugins: ['special-character', 'emoji'],
    menubar: ['insert'],
    toolbar: 'undo redo | blocks | bold italic | removeformat',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

`special-character` and `emoji` are not toolbar names. The pickers open from the **Insert** menu, so keep `'insert'` in your `menubar` list. See [menubar customization](./menubar-customization.html).

## Special character groups

| Group              | Examples                                    |
| ------------------ | ------------------------------------------- |
| **Currency**       | `$` `€` `£` `¥` `₹` `¢` `₩` `₿`             |
| **Text**           | `©` `®` `™` `§` `¶` `†` `•` `‰` `№`         |
| **Quotations**     | `‘` `’` `“` `”` `„` `‹` `›` `«` `»`         |
| **Mathematical**   | `±` `×` `÷` `√` `∞` `≈` `≠` `≤` `≥` `∑` `∫` |
| **Extended Latin** | `À` `Å` `Æ` `Ç` `É` `Ñ` `Ø` `ß` `ü`         |
| **Symbols**        | `✓` `✕` `★` `☆` `♥` `☀` `⚑` `⚠`             |
| **Arrows**         | `←` `↑` `→` `↓` `↔` `⇐` `⇒` `⇔`             |
| **Greek**          | `Ω` `Σ` `α` `β` `γ` `δ` `λ` `π`             |

## Search for a character

Search by name or by group. For example, `bitcoin` finds `₿`, `alpha` finds both Greek alphas, and `currency` finds every currency symbol.

The search covers the group you have open. Choose **All** to search everything.

## Emoji groups

The emoji picker has **Smileys & People**, **Animals & Nature**, **Food & Drink**, **Activity**, **Travel & Places**, **Objects**, **Symbols**, and **Flags**. Its search matches the emoji's name.

## Good to know

- The lists of characters and emoji are built in. You cannot add to them through `init`.
- To give one symbol its own button, call [`insertText()`](./api.html) on the editor, for example `editor.value?.insertText('©')`.
- Emoji need a database that stores full Unicode. In MySQL, use the `utf8mb4` character set.

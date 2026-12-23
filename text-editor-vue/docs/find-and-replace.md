---
title: "Find and Replace Text in the Vue 3 Rich Text Editor"
description: "Search the content of the Vue 3 editor, step through the matches, and replace one or all of them with match case, whole word and a single undo step."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/find-and-replace.md
</div>


# Find and replace in the Vue 3 editor

Users press `Ctrl+F` / `Cmd+F` in the editor, or choose **Edit → Find and replace**, to search the content and replace text. It is on by default.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('<p>Search this draft.</p>');

const editorConfig: EditorInit = {
    menubar: ['edit'],
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

If you pass your own `plugins` list, include `'find-replace'` to keep the menu item. `find-replace` is a plugin name, not a toolbar keyword.

The shortcut works while the caret is in the editor. Elsewhere on the page, `Ctrl+F` opens the browser's own search.

## The Find and replace dialog

| Control                | What it does                                                      |
| ---------------------- | ----------------------------------------------------------------- |
| **Find**               | The text to look for. The dialog shows how many matches there are |
| **Replace with**       | The new text. Leave it empty to delete the matches                |
| **Match case**         | Treats `Vue` and `vue` as different                               |
| **Whole word**         | Skips matches inside longer words                                 |
| **Previous**, **Next** | Selects the previous or next match                                |
| **Replace**            | Replaces the selected match and moves to the next one             |
| **Replace all**        | Replaces every match                                              |

## Good to know

- **Replace all** is one undo step.
- The new text takes the formatting found where the match starts.
- A match can include bold or linked text, but it never runs from one paragraph into the next.
- The search looks for the exact text you type. Patterns (regular expressions) are not supported.
- **Whole word** is made for English letters, digits and `_`. It can miss words that start or end with other letters, such as `é`.
- Matches are shown with the normal text selection, so no highlight markup ends up in your saved HTML.
- Find and replace is not available in a `readonly` or `disabled` editor.

See all [keyboard shortcuts](./editing-experience.html#keyboard-shortcuts), or the [plugins option](./configuration.html#plugins).

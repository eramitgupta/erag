---
title: "Vue 3 Editor Text Formatting: Headings, Fonts, Colors"
description: "Add headings, fonts, sizes, bold, colors, alignment and line height to the Vue 3 editor toolbar, and set your own list of blocks, fonts, sizes and colors."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/text-formatting.md
</div>


# Text formatting in the Vue 3 editor

Headings, fonts, sizes, bold and italic, colors, alignment, line height and clear formatting are all in the default toolbar. To show only some of them, list their keywords in the `toolbar` option. A `|` starts a new group.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('<h2>Release notes</h2>');

const editorConfig: EditorInit = {
    toolbar:
        'undo redo | blocks fontfamily fontsize lineheight | ' +
        'bold italic underline strikethrough superscript subscript casechange | ' +
        'forecolor backcolor | alignment | removeformat',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

## Formatting toolbar keywords

| Keyword                                                  | Control                                        | What it writes                                        |
| -------------------------------------------------------- | ---------------------------------------------- | ----------------------------------------------------- |
| `blocks`                                                 | Block type dropdown                            | `<p>`, `<h1>` to `<h6>`, `<pre>` or `<blockquote>`    |
| `fontfamily`                                             | Font dropdown                                  | Inline `font-family`                                  |
| `fontsize`                                               | Font size dropdown                             | Inline `font-size`                                    |
| `lineheight`                                             | Line height menu                               | `line-height` on the block                            |
| `bold`                                                   | Bold (`Ctrl+B` / `Cmd+B`)                      | `<strong>`                                            |
| `italic`                                                 | Italic (`Ctrl+I` / `Cmd+I`)                    | `<em>`                                                |
| `underline`                                              | Underline (`Ctrl+U` / `Cmd+U`)                 | `<u>`                                                 |
| `strikethrough`                                          | Strikethrough (`Ctrl+Shift+X` / `Cmd+Shift+X`) | `<s>`                                                 |
| `superscript`                                            | Superscript, as in x<sup>2</sup>               | `<sup>`                                               |
| `subscript`                                              | Subscript, as in H<sub>2</sub>O                | `<sub>`                                               |
| `casechange`                                             | Change case menu                               | Changes the letters: lowercase, UPPERCASE, Title Case |
| `forecolor`                                              | Text color picker                              | Inline `color`                                        |
| `backcolor`                                              | Background color picker                        | Inline `background-color`                             |
| `alignment`                                              | Alignment menu: left, center, right, justify   | `text-align` on the block                             |
| `alignleft`, `aligncenter`, `alignright`, `alignjustify` | One button per alignment                       | `text-align` on the block                             |
| `removeformat`                                           | Clear formatting                               | Removes formatting                                    |

The **Format** menu has the same tools, plus **Inline code**, which writes `<code>`. It has no fonts, sizes or colors.

For bullets, numbers and indents, see [lists and indentation](./lists-and-indentation.html). For links, see [links and anchors](./links-and-anchors.html).

## How formatting behaves

- **With text selected**, a tool changes the selected text. Click bold, italic or a similar button again to remove it.
- **With no selection**, bold, fonts, sizes and colors apply to the next text you type. Moving the caret first cancels them.
- **Blocks, alignment and line height** always change whole paragraphs or headings.
- **Dropdowns follow the caret.** They show its block type, font and size. When the text has no font or size of its own, they show the name of the control.
- **The Alignment button** shows the icon of the current alignment. With an image selected, left, center and right move the image.
- **Remove color** in both color pickers takes the color off the selected text. To remove a font or size, select the text and pick the first entry in the dropdown.
- **Change case** needs selected text.
- **Superscript and subscript** replace each other.
- **Clear formatting** removes inline styles and links from the selection, and turns headings, quotes and preformatted text into paragraphs. Alignment, line height and lists stay.

## Set your own fonts, sizes, colors and headings

Each list you pass replaces the default list:

```ts
import type { EditorInit } from '@erag/text-editor-vue';

const editorConfig: EditorInit = {
    blockFormats: [
        { label: 'Text', value: 'p' },
        { label: 'Title', value: 'h2' },
        { label: 'Subtitle', value: 'h3' },
    ],
    fontFamilyFormats: [
        { label: 'Inter', value: 'Inter, sans-serif' },
        { label: 'Georgia', value: 'Georgia, serif' },
    ],
    fontSizeFormats: [
        { label: 'Small', value: '14px' },
        { label: 'Normal', value: '16px' },
        { label: 'Large', value: '20px' },
    ],
    lineHeightFormats: [
        { label: 'Compact', value: '1.2' },
        { label: 'Normal', value: '1.5' },
        { label: 'Relaxed', value: '2' },
    ],
    textColors: ['#111827', '#dc2626', '#2563eb'],
    backgroundColors: ['#fef08a', '#bbf7d0', '#bfdbfe'],
};
```

| Option              | Default                                                                                                                                       |
| ------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `blockFormats`      | Paragraph, Heading 1 to 6, Preformatted, Blockquote                                                                                           |
| `fontFamilyFormats` | Arial, Book Antiqua, Comic Sans MS, Courier New, Georgia, Helvetica, Impact, Symbol, Tahoma, Terminal, Times New Roman, Trebuchet MS, Verdana |
| `fontSizeFormats`   | `8pt`, `10pt`, `12pt`, `14pt`, `18pt`, `24pt`, `36pt`                                                                                         |
| `lineHeightFormats` | `1`, `1.1`, `1.2`, `1.3`, `1.4`, `1.5`, `1.75`, `2`                                                                                           |
| `textColors`        | A palette of 40 colors                                                                                                                        |
| `backgroundColors`  | The same 40 colors                                                                                                                            |

Things to watch:

- The editor does not load fonts. Load web fonts in your page first.
- `blockFormats` changes the toolbar dropdown only. **Format → Blocks** always lists all nine types.
- Users can still pick any color with **Custom** in the color pickers.
- In a table with highlighted cells, **Background color** colors the cells, not the text.

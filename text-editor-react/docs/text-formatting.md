---
title: "Text Formatting in the React Editor"
description: "Set up headings, fonts, sizes, colors, alignment, line height, change case, and clear formatting in the React Editor by listing keywords in init.toolbar."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/text-formatting.md
</div>


# Text Formatting in the React Editor

Formatting in the React `Editor` is controlled by the keywords you put in the `toolbar` string of the `init` prop: headings, font family and size, bold and italic, colors, alignment, line height, change case, and clear formatting. Standard commands run on `document.execCommand` with Range and Selection APIs, so they join the browser's native undo history, and the formatted HTML comes back through `onChange`.

Lists and indentation have their own page, [lists and indentation](./lists-and-indentation.html). To insert symbols or emoji, see [special characters](./special-characters.html), and for hyperlinks see [links and anchors](./links-and-anchors.html).

---

## Formatting Controls and Toolbar Items

Include any of the following formatting keywords in your `init.toolbar` string:

```tsx
import { useState } from 'react';
import { Editor, type EditorInit } from '@erag/text-editor-react';

const editorConfig: EditorInit = {
    toolbar:
        'undo redo | blocks fontfamily fontsize | ' +
        'bold italic underline strikethrough superscript subscript casechange | ' +
        'forecolor backcolor | ' +
        'lineheight alignment | ' +
        'removeformat',
};

export default function StyledEditor() {
    const [content, setContent] = useState('<h2>Release notes</h2>');

    return <Editor value={content} onChange={setContent} init={editorConfig} />;
}
```

---

## Detailed Control List

| Toolbar Control       | Keyword         | Function                                                                                                      |
| :-------------------- | :-------------- | :------------------------------------------------------------------------------------------------------------ |
| **Blocks / Headings** | `blocks`        | Dropdown menu to convert paragraph into `<h1>` through `<h6>`, `<p>`, `<blockquote>`, or `<pre>` code blocks. |
| **Font Family**       | `fontfamily`    | Select a configured family such as Arial, Georgia, Courier New, Times New Roman, or Verdana.                  |
| **Font Size**         | `fontsize`      | Select font sizes (e.g. 8pt to 36pt).                                                                         |
| **Line Height**       | `lineheight`    | Opens one grouped dropdown using the configured `lineHeightFormats`.                                          |
| **Bold**              | `bold`          | Toggles `<strong>` / `<b>` bold text formatting (`Ctrl+B` / `Cmd+B`).                                         |
| **Italic**            | `italic`        | Toggles `<em>` / `<i>` italic text formatting (`Ctrl+I` / `Cmd+I`).                                           |
| **Underline**         | `underline`     | Toggles `<u>` underline formatting (`Ctrl+U` / `Cmd+U`).                                                      |
| **Strikethrough**     | `strikethrough` | Toggles `<del>` / `<s>` strikethrough formatting.                                                             |
| **Superscript**       | `superscript`   | Toggles `<sup>` superscript text (e.g. x<sup>2</sup>).                                                        |
| **Subscript**         | `subscript`     | Toggles `<sub>` subscript text (e.g. H<sub>2</sub>O).                                                         |
| **Change Case**       | `casechange`    | Dropdown menu offering **UPPERCASE**, **lowercase**, and **Title Case** conversions.                          |
| **Text Color**        | `forecolor`     | Color picker dropdown for text foreground color, saved as `<span style="color: …">`.                          |
| **Background Color**  | `backcolor`     | Color picker dropdown for text highlight / background fill color.                                             |
| **Alignment Group**   | `alignment`     | One dropdown containing left, center, right, and justify with matching icons.                                 |
| **Align Left**        | `alignleft`     | Aligns text paragraph to the left.                                                                            |
| **Align Center**      | `aligncenter`   | Centers text paragraph.                                                                                       |
| **Align Right**       | `alignright`    | Aligns text paragraph to the right.                                                                           |
| **Justify**           | `alignjustify`  | Justifies text across full container width.                                                                   |
| **Remove Formatting** | `removeformat`  | Strips inline formatting, styles, and tags from selection.                                                    |

Font family and text color are written as styled spans (`<span style="font-family: …">` and `<span style="color: …">`), so they survive the sanitizer and are kept when the HTML is saved and loaded again. Older content that still contains `<font face="…">` or `<font color="…">` is converted to the same styled spans when it is loaded.

The Format menubar also provides **Inline code** and **Line height**. **Inline code** wraps the selected text in a `<code>` element; with the caret inside existing inline code, it removes the `<code>` wrapper. It needs selected text and does nothing on a plain caret. Use **Blocks → Preformatted** for a `<pre>` code block. Line-height choices come from `lineHeightFormats`, are available from both the toolbar and menubar, and are applied as an inline `line-height` style.

```ts
const editorConfig: EditorInit = {
    lineHeightFormats: [
        { label: 'Compact', value: '1.2' },
        { label: 'Normal', value: '1.5' },
        { label: 'Relaxed', value: '2' },
    ],
};
```

The grouped `alignment` control is the default toolbar presentation. The individual `alignleft`, `aligncenter`, `alignright`, and `alignjustify` keywords remain available when separate buttons are preferred.

Bold, italic, underline, and similar commands can establish the format used for subsequent typing when the caret is collapsed. **Change case** requires an active text selection. **Clear formatting** removes formatting from the selection and resets the active block to a paragraph.

The default families are Arial, Book Antiqua, Comic Sans MS, Courier New, Georgia, Helvetica, Impact, Symbol, Tahoma, Terminal, Times New Roman, Trebuchet MS, and Verdana. Default sizes are `8pt`, `10pt`, `12pt`, `14pt`, `18pt`, `24pt`, and `36pt`.

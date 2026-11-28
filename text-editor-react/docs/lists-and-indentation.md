---
title: "Lists and Checklists in React Editor"
description: "Add bulleted, numbered, and checklist lists with indent and outdent to the React Editor through the init toolbar string, with clean list HTML output."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/lists-and-indentation.md
</div>


# Lists, Checklists and Indentation in React

The React `Editor` builds bulleted lists (`<ul>`), numbered lists (`<ol>`), checklists, nested lists, and paragraph indentation from toolbar keywords you set in the `init` prop. Checked boxes are stored in the HTML itself, so the string you receive from `onChange` already holds the checklist state when you save it.

Other inline and block styles, such as headings, fonts, and alignment, are covered in [text formatting](./text-formatting.html).

---

## Toolbar Configuration

Add list and indentation controls to your `init.toolbar`:

```tsx
import { useState } from 'react';
import { Editor, type EditorInit } from '@erag/text-editor-react';

const editorConfig: EditorInit = {
    toolbar:
        'undo redo | blocks | bullist numlist checklist outdent indent | removeformat',
};

export default function TaskNotes() {
    const [content, setContent] = useState('<ul><li>First item</li></ul>');

    return <Editor value={content} onChange={setContent} init={editorConfig} />;
}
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

Inside a table cell, `Tab` and `Shift+Tab` move between cells instead; see the [table editor](./table-editor.html).

---

## Bulleted and numbered style groups

`bullist` and `numlist` are separate dropdown controls and keep their own list icon. Each dropdown presents a visual preview grid:

- **Bulleted list:** default, circle, disc, and square markers.
- **Numbered list:** decimal, lower alpha, lower Greek, lower Roman, upper alpha, and upper Roman markers.

Selecting a preview creates or updates the current list and applies its `list-style-type`. Arrow keys navigate the preview grid, `Home` and `End` jump to the first or last style, and `Escape` closes it.

### Clean list HTML

Lists are never left nested inside a paragraph. Turning `<p>one</p>` into a bulleted list produces `<ul><li>one</li></ul>`, not `<p><ul>…</ul></p>`, so the saved HTML stays the same after it is parsed again. Turning a list off, or outdenting its last level, puts the text back into a `<p>`. After list changes and indent/outdent, the editor also removes font styles the browser copies onto the moved text when they match what the text already inherits.

---

## Interactive checklists

Add `checklist` to the toolbar and keep the `lists` plugin enabled. The same action is also available through **Insert → Checklist**.

- Clicking the command converts the current unordered list into a checklist.
- Clicking it again inside an active checklist converts the content back to a normal unordered list.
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

`@erag/text-editor-react` solves this issue out of the box by applying package-scoped styles inside `.erag-editor__content`. This guarantees that lists and nested levels render cleanly inside the editor without requiring global application CSS modifications.

---
title: "Find and Replace in the React Editor"
description: "Search and replace text in the React rich text editor with match case, whole word, next, previous and replace all, opened with Ctrl+F or the Edit menu."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/find-and-replace.md
</div>


# Find and replace text in the React editor

The `find-replace` plugin adds a search and replace dialog to the React `Editor`. Users open it from the Edit menu or with `Ctrl+F` / `Cmd+F` while the editor has focus. A replacement is a normal edit, so the new HTML reaches your `onChange` handler the same way typed text does.

---

## Configuration

Enable the `find-replace` plugin:

```ts
const editorConfig: EditorInit = {
    plugins: ['find-replace'],
    menubar: ['edit'],
    toolbar: 'undo redo | bold italic | removeformat',
};
```

In a component, pass the config through `init`:

```tsx
import { useState } from 'react';
import { Editor, type EditorInit } from '@erag/text-editor-react';

const editorConfig: EditorInit = {
    plugins: ['history', 'formatting', 'find-replace'],
    menubar: ['edit'],
};

export default function SearchableEditor() {
    const [content, setContent] = useState('<p>Search this draft.</p>');

    return <Editor value={content} onChange={setContent} init={editorConfig} />;
}
```

An explicit `plugins` array filters other plugin-backed controls, as explained in the [configuration reference](./configuration.html#plugins).

---

## Interactive Find and Replace Dialog

Navigate to **Edit → Find and replace** or press `Ctrl+F` / `Cmd+F` while the editor is focused to open the dialog. `find-replace` is a plugin and menu action; it is not a toolbar keyword.

1. **Find Input**: Enter search term.
2. **Replace With Input**: Enter replacement string.
3. **Match Case Checkbox**: Toggle case-sensitive matching.
4. **Whole Word Checkbox**: Exclude partial-word matches.
5. **Find Next / Previous**: Step through matching occurrences in the document canvas.
6. **Replace**: Replaces the current occurrence.
7. **Replace All**: Replaces all matching occurrences and updates the document.

Previous and Next use the browser selection to show the active match. The editor does not insert permanent highlight spans into the saved HTML.

`Ctrl+F` is listed with the other [keyboard shortcuts](./editing-experience.html#keyboard-shortcuts). For other insert tools enabled the same way, see [horizontal rules and date-time](./horizontal-rules-and-datetime.html).

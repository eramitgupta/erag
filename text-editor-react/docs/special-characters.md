---
title: "Special Characters and Emoji in React"
description: "Add a searchable symbol dialog and an emoji picker to the React Editor by listing special-character and emoji in the plugins array of the init prop."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/special-characters.md
</div>


# Special Characters and Emoji in React

The React `Editor` ships two Insert-menu pickers: a searchable dialog for math, currency, quotation, arrow, Greek, and extended Latin symbols, and a separate emoji picker. Both are plugins rather than toolbar keywords, so you enable them by listing `special-character` and `emoji` in the `plugins` array of the `init` prop and keeping `insert` in the menubar. The chosen character is inserted at the caret and reaches your state through `onChange`.

Both pickers sit in the Insert menu described in [menubar customization](./menubar-customization.html). For bold, colors, and other styling of the inserted text, see [text formatting](./text-formatting.html).

---

## Configuration

Enable the `special-character` plugin:

```tsx
import { useState } from 'react';
import { Editor, type EditorInit } from '@erag/text-editor-react';

const editorConfig: EditorInit = {
    plugins: ['special-character', 'emoji'],
    menubar: ['insert'],
    toolbar: 'undo redo | blocks | bold italic | removeformat',
};

export default function PriceNotes() {
    const [content, setContent] = useState('');

    return <Editor value={content} onChange={setContent} init={editorConfig} />;
}
```

---

## Categories and Features

Opening **Insert → Special character** launches a categorized modal:

- 🔍 **Search Input**: Live filter across all characters by name or symbol.
- 🔣 **Category Tabs**:
    - **Currency**: `€`, `£`, `¥`, `₹`, `¢`, `¤`, `₠`, `₢`, `₣`, `₤`, `₱`
    - **Quotations**: `«`, `»`, `“`, `”`, `‘`, `’`, `‹`, `›`, `„`
    - **Mathematical**: `±`, `×`, `÷`, `≠`, `≈`, `≤`, `≥`, `∞`, `∑`, `∏`, `√`, `∂`, `∫`
    - **Symbols and Arrows**: `©`, `®`, `™`, `§`, `¶`, `†`, `‡`, `←`, `↑`, `→`, `↓`, `↔`
    - **Extended Latin and Greek**: `α`, `β`, `γ`, `δ`, `λ`, `π`, `Ω`, `Æ`, `Ø`, `Å`

Clicking any symbol instantly inserts it at the active editor selection caret and closes the dialog.

## Emoji picker

**Insert → Emoji** opens a separate searchable, categorized emoji picker. `special-character` and `emoji` are plugin names; neither is a toolbar keyword. Keep both in `plugins` when you want both Insert-menu actions.

Emoji categories include **Smileys and People**, **Animals and Nature**, **Food and Drink**, **Activity**, **Travel and Places**, **Objects**, **Symbols**, and **Flags**. Search matches the emoji label, and selecting a result inserts its Unicode value at the saved caret.

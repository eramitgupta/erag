---
title: "Dividers and Date/Time in React"
description: "Insert horizontal rule dividers and current date or time stamps in the React editor, and set dateFormats and timeFormats with Intl.DateTimeFormat options."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/horizontal-rules-and-datetime.md
</div>


# Horizontal rules and date/time stamps in React

Two small plugins in the React editor handle section breaks and timestamps. `horizontal-rule` adds the `hr` toolbar button, and `date-time` adds **Insert → Date/time**. The formats on offer come from the `dateFormats` and `timeFormats` lists in the `init` prop, written as standard `Intl.DateTimeFormat` options.

---

## Configuration

Include `horizontal-rule` and `date-time` plugins:

```ts
const editorConfig: EditorInit = {
    plugins: ['horizontal-rule', 'date-time'],
    menubar: ['insert'],
    toolbar: 'undo redo | blocks | bold italic | hr removeformat',
};
```

---

## Horizontal Rules (`hr`)

Clicking the **Horizontal Rule** (`hr`) button inserts a thematic section break line (`<hr>` element) at the cursor position.

```html
<hr />
<p><br /></p>
```

The trailing paragraph gives the caret a valid place to continue typing after the divider.

---

## Date and Time Stamps (`date-time`)

Open **Insert → Date/time** and choose a configured value. Date and time values are generated when the menu opens, so they do not become stale. `date-time` is a plugin name, not a toolbar keyword.

```ts
const editorConfig: EditorInit = {
    dateFormats: [
        {
            label: 'Long date',
            type: 'date',
            options: { year: 'numeric', month: 'long', day: 'numeric' },
        },
    ],
    timeFormats: [
        {
            label: '24-hour time',
            type: 'time',
            options: { hour: '2-digit', minute: '2-digit', hour12: false },
        },
    ],
};
```

In a component, pass the formats through `init` with the rest of your config:

```tsx
import { useState } from 'react';
import { Editor, type EditorInit } from '@erag/text-editor-react';

const editorConfig: EditorInit = {
    toolbar: 'undo redo | bold italic | hr',
    timeFormats: [
        {
            label: '12-hour time',
            type: 'time',
            options: { hour: 'numeric', minute: '2-digit', hour12: true },
        },
    ],
};

export default function MeetingNotes() {
    const [notes, setNotes] = useState('');

    return <Editor value={notes} onChange={setNotes} init={editorConfig} />;
}
```

All formatting lists, including these two, are in the [configuration reference](./configuration.html#formatting-choices).

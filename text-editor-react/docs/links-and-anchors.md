---
title: "Links and Anchors in React Editor"
description: "Let React users insert, edit, and unlink safe hyperlinks and add bookmark anchors by enabling the link and anchor plugins in the Editor init prop."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/links-and-anchors.md
</div>


# Links and Anchors in the React Editor

Put `link` and `anchor` in the `plugins` list of the `init` prop and the React `Editor` gets a link dialog plus an Insert-menu anchor action. The dialog inserts, edits, and removes hyperlinks; an anchor adds a bookmark element with a generated ID that other links can point to. Each change reaches your component state through `onChange` as plain `<a>` markup.

Video, audio, and iframe URLs are handled by a separate dialog, described in [media and embeds](./media-and-embeds.html).

---

## Toolbar and Menubar Configuration

Add `link` and `anchor` controls to your configuration:

```ts
const editorConfig: EditorInit = {
    plugins: ['link', 'anchor'],
    menubar: ['insert'],
    toolbar: 'undo redo | blocks | bold italic | link removeformat',
};
```

Pass that object to the component as usual:

```tsx
import { useState } from 'react';
import { Editor } from '@erag/text-editor-react';

export default function ArticleEditor() {
    const [content, setContent] = useState(
        '<p>Read the <a href="https://example.com">guide</a>.</p>',
    );

    return <Editor value={content} onChange={setContent} init={editorConfig} />;
}
```

---

## Link Insertion and Edit Dialog

Clicking the **Link** icon in the toolbar or navigating to **Insert → Link** opens the Link Modal Dialog with the following options:

1. **URL (`href`)**: Target hyperlink web address or mailto URL.
2. **Text to Display**: Text label inserted inside `<a href="...">Text</a>`.
3. **Title Attribute**: Accessibility tooltip title attribute. When it is left empty, no `title` attribute is written.
4. **Open in New Tab (`target="_blank"`)**: Adds `target="_blank"` and `rel="noopener noreferrer"` for external links.

Unsafe URL protocols are rejected; the [security page](./security.html) explains what the sanitizer keeps and removes.

### Modifying Existing Links

Positioning your caret inside an existing link and clicking the **Link** button re-populates the dialog with existing values for quick editing. Click **Unlink** in the dialog to strip the `<a>` tag while keeping the text intact. The caret only needs to be inside the link; you do not have to select its text first.

---

## Anchors (`anchor`)

Anchors create an empty bookmark element with a generated ID. `anchor` is an Insert-menu action rather than a toolbar keyword.

1. Place the caret where the bookmark should live.
2. Select **Insert → Anchor** from the menubar.
3. Read the generated `id` from the HTML source when creating a matching `#id` link.

```html
<a id="generated-id" name="anchor"></a>
```

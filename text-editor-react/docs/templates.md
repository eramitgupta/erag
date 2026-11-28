---
title: "Content Templates in React Editor"
description: "Give React users grouped, searchable HTML templates through init.templates, preview each one before insert, and handle inserts with onTemplateInsert."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/templates.md
</div>


# Content Templates in the React Editor

Templates are reusable HTML snippets, such as quick email replies, proposal headers, or meeting notes, that users insert at the caret. In React you supply them as an `EditorTemplateItem[]` array on the `templates` key of the `init` prop, and the `onTemplateInsert` callback prop tells your component which template was used.

Template content can include [merge tags](./merge-tags.html) such as <code>&#123;&#123;client.name&#125;&#125;</code>. The [Laravel and Inertia guide](./laravel-integration.html) shows how to replace them on the server right after a template is inserted.

---

## Key Highlights

- 📋 **Your own snippets**: Pass any number of HTML templates in `init.templates.items`; nothing is bundled.
- 🔍 **Search and group tabs**: Users find a template by its label or description and narrow the list by `group`.
- 👁️ **Preview first**: The dialog shows the sanitized HTML before anything is added to the document.
- 🎯 **Inserted at the caret**: Content goes where the cursor was, and `onChange` receives the updated HTML.

---

## Configuration and Item Properties

Define template items in `init.templates`:

```ts
import type { EditorInit, EditorTemplateItem } from '@erag/text-editor-react';

const templateItems: EditorTemplateItem[] = [
    {
        id: 'message-received',
        label: 'Message Received',
        description: 'Confirm that a request was received.',
        group: 'Quick Replies',
        content:
            '<p>Hi {{client.name}},</p><p>We received your message and will get back to you shortly.</p>',
    },
    {
        id: 'progress-update',
        label: 'Progress Update',
        description: 'Share a brief progress update with the client.',
        group: 'Quick Replies',
        content:
            '<p>Hi {{client.name}},</p>' +
            '<p>Just a quick note to let you know we are working on your request.</p>' +
            '<p>Best regards,<br>{{consultant.name}}</p>',
    },
    {
        id: 'hero-with-link',
        label: 'Hero Header Block',
        description: 'A reusable introduction block with call to action link.',
        group: 'Hero Blocks',
        content:
            '<h2>Welcome, {{client.name}}</h2>' +
            '<p>Your proposal is ready for review.</p>' +
            '<p><a href="/proposals">Review Proposal</a></p>',
    },
];

const editorConfig: EditorInit = {
    templates: {
        enabled: true,
        items: templateItems,
    },
};
```

| Option    | Type                   | Default | Description                                     |
| --------- | ---------------------- | ------- | ----------------------------------------------- |
| `enabled` | `boolean`              | `true`  | Enables an object-based template configuration. |
| `items`   | `EditorTemplateItem[]` | `[]`    | Consumer-owned templates shown by the picker.   |

No starter templates are bundled. The Templates menu appears only when the feature is enabled and at least one item is configured.

### Template Item Interface (`EditorTemplateItem`)

| Property      | Type               | Required | Description                                                                  |
| :------------ | :----------------- | :------- | :--------------------------------------------------------------------------- |
| `id`          | `string \| number` | **Yes**  | Stable identifier for the template item.                                     |
| `label`       | `string`           | **Yes**  | Display title shown in the list and dialog.                                  |
| `content`     | `string`           | **Yes**  | HTML content string inserted into the editor.                                |
| `group`       | `string`           | Optional | Category name for group tab filtering (e.g. `Quick Replies`, `Hero Blocks`). |
| `description` | `string`           | Optional | Short summary description shown under the label.                             |

---

## Interactive Template Modal Dialog

Enabling templates adds a dynamic top-level **Templates** menubar entry when configured items exist. If `menubar` is an explicit array, include `'templates'` at the desired position (see [menubar customization](./menubar-customization.html)).

Opening the modal presents:

1. **Search Bar**: Instant filter by template name, description, or group.
2. **Category Tabs**: Filter templates by specified `group` names.
3. **Live Preview Frame**: Displays how the template's HTML will render once inserted.
4. **Insert Button**: Inserts the selected template at the cursor location and closes the modal.

---

## Template Events

Pass an `onTemplateInsert` callback prop to trigger application behavior whenever a user inserts a template:

```tsx
import { useState } from 'react';
import { Editor, type TemplateInsertEvent } from '@erag/text-editor-react';

export default function App() {
    const [content, setContent] = useState('');

    function handleTemplateInsert(event: TemplateInsertEvent) {
        console.log('Inserted template ID:', event.item.id);
        console.log('Inserted template label:', event.item.label);
    }

    return (
        <Editor
            value={content}
            onChange={setContent}
            init={editorConfig}
            onTemplateInsert={handleTemplateInsert}
        />
    );
}
```

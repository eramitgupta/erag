---
title: "Content Templates in the Vue 3 Rich Text Editor"
description: "Add reusable HTML templates to the Vue 3 rich text editor. Set up the searchable picker with preview, group items, use merge tags, and handle insert events."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/templates.md
</div>


# Content templates for the Vue 3 editor

Give people ready-made content to insert: reply texts, proposal intros, report outlines. They open **Templates** in the menubar, preview one, and insert it at the caret.

## Quick start

Pass a `templates` object with your list. That is enough to turn the feature on.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type EditorTemplateItem,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');

const templates: EditorTemplateItem[] = [
    {
        id: 'message-received',
        label: 'Message received',
        description: 'Confirm that you got the request.',
        group: 'Quick replies',
        content:
            '<p>Hi there,</p><p>We got your message and will reply soon.</p>',
    },
    {
        id: 'proposal-intro',
        label: 'Proposal intro',
        description: 'Heading, short text, and a link.',
        group: 'Proposals',
        content:
            '<h2>Your proposal is ready</h2>' +
            '<p><a href="/proposals">Review the proposal</a></p>',
    },
];

const editorConfig: EditorInit = {
    templates: {
        items: templates,
    },
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

## Template options

| Option    | Type                   | Default                        | What it does                                               |
| --------- | ---------------------- | ------------------------------ | ---------------------------------------------------------- |
| `items`   | `EditorTemplateItem[]` | `[]`                           | Your templates. The package has none built in.             |
| `enabled` | `boolean`              | `true` when you pass an object | Set it to `false` to turn templates off but keep the list. |

### Template item fields

| Field         | Type               | Required | What it is for                                        |
| ------------- | ------------------ | -------- | ----------------------------------------------------- |
| `id`          | `string \| number` | Yes      | A unique ID for the template.                         |
| `label`       | `string`           | Yes      | The name shown in the list.                           |
| `content`     | `string`           | Yes      | The HTML to insert.                                   |
| `description` | `string`           | No       | A short line under the name.                          |
| `group`       | `string`           | No       | A heading to list it under. Without one: **General**. |

## Show the Templates menu

The **Templates** menu shows when you have at least one item. If you set your own `menubar` or `plugins` list, add `'templates'` to it:

```ts
const editorConfig: EditorInit = {
    menubar: ['file', 'edit', 'insert', 'templates', 'format'],
    templates: {
        items: templates,
    },
};
```

See [menubar customization](./menubar-customization.html) for the other menus.

## How the template picker works

1. **Search** by name, description, or group.
2. **Click** a template to preview it.
3. Click **Insert**, or double-click the template.

The template goes in at the caret and replaces any selected text. The rest of the document stays as it is.

The preview and the inserted HTML go through the editor's sanitizer, so tags and attributes outside your allowlist are removed. See [security and sanitization](./security.html).

## Run code after a template is inserted

Listen for `template-insert`. The payload is `{ item }`, the template that was picked. `v-model` already holds the new HTML when the event fires.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type TemplateInsertEvent,
} from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    templates: {
        items: [{ id: 'hello', label: 'Hello', content: '<p>Hello!</p>' }],
    },
};

function handleTemplateInsert(event: TemplateInsertEvent): void {
    console.log('Inserted template', event.item.id);
}
</script>

<template>
    <Editor
        v-model="content"
        :init="editorConfig"
        @template-insert="handleTemplateInsert"
    />
</template>
```

## Use merge tags in a template

Write the placeholder straight into `content`:

```ts
const greeting: EditorTemplateItem = {
    id: 'greeting',
    label: 'Greeting',
    content: '<p>Hi {{client.name}},</p>',
};
```

This inserts plain text, not a [merge tag](./merge-tags.html) chip. Your server can replace it all the same: see [replace merge tags with real values](./merge-tags.html#replace-merge-tags-with-real-values).

To get a chip that people cannot edit by accident, write the chip markup in the template:

```ts
const greetingWithChip: EditorTemplateItem = {
    id: 'greeting-chip',
    label: 'Greeting with chip',
    content:
        '<p>Hi <span class="erag-merge-tag" data-erag-merge-tag="true"' +
        ' data-erag-merge-tag-value="{{client.name}}"' +
        ' contenteditable="false">{{client.name}}</span>,</p>',
};
```

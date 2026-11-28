---
title: "TypeScript Types for Vue 3 Editor"
description: "Typed props, emits, and exposed methods for @erag/text-editor-vue: EditorProps, EditorEmits, EditorInstance for template refs, and feature types."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/types.md
</div>


# TypeScript Types for the Vue 3 Editor

`@erag/text-editor-vue` publishes declaration files with its ESM build, so `<script setup lang="ts">` code gets typed props, emits, and exposed methods. `EditorProps` describes `modelValue` and the other props, `EditorEmits` lists every event, and `EditorInstance` types a template ref. Use `import type` for these names so they are removed at build time.

You will see these types used on [using the Editor component](./usage.html), [mentions](./mentions.html), [merge tags](./merge-tags.html), and [templates](./templates.html).

```ts
import type {
    EditorEmits,
    EditorInit,
    EditorInstance,
    EditorMenuName,
    EditorPluginName,
    EditorProps,
    EditorTemplateItem,
    EditorTemplatesConfig,
    EditorToolbarGroup,
    ImageBlobInfo,
    ImageDeleteInfo,
    ImagesDeleteHandler,
    ImagesUploadHandler,
    MentionConfig,
    MentionItem,
    MentionRemoveEvent,
    MentionSearchEvent,
    MentionSelectEvent,
    MergeTagConfig,
    MergeTagItem,
    MergeTagRemoveEvent,
    MergeTagSelectEvent,
    TemplateInsertEvent,
} from '@erag/text-editor-vue';
```

## Editor contracts

### `EditorProps`

```ts
interface EditorProps {
    modelValue?: string;
    init?: EditorInit;
    disabled?: boolean;
    readonly?: boolean;
    id?: string;
    name?: string;
    ariaLabel?: string;
}

const props: EditorProps = {
    modelValue: '<p>Hello</p>',
    ariaLabel: 'Email body',
};
```

`EditorInit` is documented option by option in the [configuration reference](/configuration.html). `EditorInstance` and `EditorEmits` are documented in the [API reference](/api.html).

A typed template ref and event handler in a single-file component:

```vue
<script setup lang="ts">
import { shallowRef, useTemplateRef } from 'vue';
import {
    Editor,
    type EditorInstance,
    type MentionSelectEvent,
} from '@erag/text-editor-vue';

const content = shallowRef('');
const editorRef = useTemplateRef<EditorInstance>('editorRef');

function handleMentionSelect(event: MentionSelectEvent): void {
    console.log(event.item.label, editorRef.value?.getText());
}
</script>

<template>
    <Editor ref="editorRef" v-model="content" @mention-select="handleMentionSelect" />
</template>
```

### `EditorMenuName`

```ts
type EditorMenuName =
    | 'file'
    | 'edit'
    | 'view'
    | 'insert'
    | 'merge-tags'
    | 'templates'
    | 'format'
    | 'tools'
    | 'table'
    | 'help';

const menus: EditorMenuName[] = ['file', 'edit', 'insert', 'help'];
```

### `EditorPluginName`

Plugin names identify supported editor capabilities. An explicit array filters plugin-backed controls; core history, formatting, and list controls are still selected through `toolbar` and `menubar`.

```ts
const plugins: EditorPluginName[] = [
    'history',
    'formatting',
    'lists',
    'link',
    'image',
    'media',
    'table',
    'code',
    'preview',
    'fullscreen',
    'find-replace',
    'special-character',
    'emoji',
    'horizontal-rule',
    'anchor',
    'merge-tags',
    'templates',
    'date-time',
];
```

### `EditorToolbarGroup`

The array form and string form use the same toolbar renderer.

```ts
const toolbar: EditorToolbarGroup[] = [
    { name: 'history', items: ['undo', 'redo'] },
    { name: 'text', items: ['bold', 'italic', 'underline'] },
    { name: 'insert', items: ['link', 'image', 'table'] },
];
```

Valid item names are: `undo`, `redo`, `blocks`, `fontfamily`, `fontsize`, `lineheight`, `bold`, `italic`, `underline`, `strikethrough`, `superscript`, `subscript`, `casechange`, `forecolor`, `backcolor`, `alignment`, `alignleft`, `aligncenter`, `alignright`, `alignjustify`, `bullist`, `numlist`, `checklist`, `outdent`, `indent`, `link`, `image`, `media`, `table`, `hr`, `removeformat`, `code`, `preview`, `fullscreen`, and `more`.

## Mention types

```ts
interface MentionItem {
    id: string | number;
    label: string;
    description?: string;
    avatar?: string;
    value?: string;
}

interface MentionConfig {
    enabled?: boolean;
    minimumCharacters?: number;
    debounce?: number;
    limit?: number;
    items?:
        | MentionItem[]
        | ((
              query: string,
              signal: AbortSignal,
          ) => MentionItem[] | Promise<MentionItem[]>);
}
```

`MentionItem` intentionally has no arbitrary metadata field. Keep application-specific data outside the editor item.

```ts
const mention: MentionItem = {
    id: 7,
    label: 'Amit Gupta',
    description: 'Senior Software Developer',
    value: 'amit@example.com',
};

const searchEvent: MentionSearchEvent = { query: 'am' };
const selectEvent: MentionSelectEvent = { item: mention, query: 'am' };
const removeEvent: MentionRemoveEvent = { item: mention };
```

## Merge-tag types

```ts
interface MergeTagItem {
    value: string;
    name?: string;
    group?: string;
}

interface MergeTagConfig {
    enabled?: boolean;
    limit?: number;
    items?: MergeTagItem[];
}

const tag: MergeTagItem = {
    value: '{{client.name}}',
    name: 'Client name',
    group: 'Client',
};

const selected: MergeTagSelectEvent = { item: tag, query: 'client' };
const removed: MergeTagRemoveEvent = { item: tag };
```

The optional `name` is a friendly label for autocomplete and sidebar lists. The normalized wrapped `value` remains the inserted token and both fields are included in select/remove events when available.

## Template types

```ts
interface EditorTemplateItem {
    id: string | number;
    label: string;
    content: string;
    group?: string;
    description?: string;
}

interface EditorTemplatesConfig {
    enabled?: boolean;
    items?: EditorTemplateItem[];
}

const template: EditorTemplateItem = {
    id: 'follow-up',
    label: 'Follow-up message',
    description: 'A short follow-up for a client.',
    group: 'Quick replies',
    content: '<p>Hello {{client.name}},</p><p>Just checking in.</p>',
};

const event: TemplateInsertEvent = { item: template };
```

## Image types

```ts
interface ImageBlobInfo {
    id(): string;
    name(): string;
    filename(): string;
    blob(): Blob;
    base64(): string;
    blobUri(): string;
}

type ImagesUploadHandler = (
    blobInfo: ImageBlobInfo,
    progress: (percentage: number) => void,
) => Promise<string>;
```

```ts
interface ImageDeleteInfo {
    src: string;
    alt: string;
    width: number;
    height: number;
}

type ImagesDeleteHandler = (image: ImageDeleteInfo) => void | Promise<void>;

const removeImage: ImagesDeleteHandler = async (image) => {
    await fetch('/api/editor-images', {
        method: 'DELETE',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ src: image.src }),
    });
};
```

The delete callback receives rendered dimensions. The editor emits the same `ImageDeleteInfo` only after removal succeeds.

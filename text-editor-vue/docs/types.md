---
title: "TypeScript Types for the Vue 3 Rich Text Editor"
description: "All public TypeScript types of @erag/text-editor-vue: props, events, template ref, headless commands, mentions, merge tags, templates and images."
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

The package ships its own types, so there is nothing extra to install. Import what you need with `import type`:

```ts
import type {
    EditorCommandName,
    EditorControls,
    EditorDialogName,
    EditorEmits,
    EditorInit,
    EditorInstance,
    EditorMenuName,
    EditorPluginName,
    EditorProps,
    EditorSelectionFormats,
    EditorTemplateItem,
    EditorTemplatesConfig,
    EditorToolbarGroup,
    ImageBlobInfo,
    ImageDeleteInfo,
    ImagesDeleteHandler,
    ImagesUploadHandler,
    ImageUploadErrorEvent,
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

`EditorCommandName`, `EditorControls`, `EditorDialogName`, `EditorSelectionFormats` and `ImageUploadErrorEvent` need version 1.4.0 or newer.

## Component types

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

Where to find the other three:

- `EditorInit`: every option is in the [configuration reference](./configuration.html).
- `EditorEmits`: see [events](./api.html#events-editoremits).
- `EditorInstance`: see [methods](./api.html#exposed-methods-editorinstance).

A typed template ref and event handler:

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

### Headless types

Use these when you [build your own toolbar](./headless.html).

```ts
interface EditorControls {
    runCommand(command: EditorCommandName, value?: string): void;
    openDialog(dialog: EditorDialogName | 'forecolor' | 'backcolor'): void;
    isActive(command: EditorCommandName, value?: string): boolean;
    canRun(command: EditorCommandName): boolean;
    getFormats(): EditorSelectionFormats;
}

interface EditorSelectionFormats {
    blocks: string;
    fontfamily: string;
    fontsize: string;
}
```

`EditorInstance` includes everything in `EditorControls`. The names inside `EditorCommandName` and `EditorDialogName` are listed under [commands](./headless.html#commands) and [built-in dialogs](./headless.html#built-in-dialogs).

### `EditorMenuName`

The names you can use in `menubar`.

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

The names you can use in `plugins`. See [how plugins work](./configuration.html#plugins).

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

Use this when you write `toolbar` as an array. The string form, such as `'undo redo | bold italic'`, does the same.

```ts
const toolbar: EditorToolbarGroup[] = [
    { name: 'history', items: ['undo', 'redo'] },
    { name: 'text', items: ['bold', 'italic', 'underline'] },
    { name: 'insert', items: ['link', 'image', 'table'] },
];
```

Item names: `undo`, `redo`, `blocks`, `fontfamily`, `fontsize`, `lineheight`, `bold`, `italic`, `underline`, `strikethrough`, `superscript`, `subscript`, `casechange`, `forecolor`, `backcolor`, `alignment`, `alignleft`, `aligncenter`, `alignright`, `alignjustify`, `bullist`, `numlist`, `checklist`, `outdent`, `indent`, `link`, `image`, `media`, `table`, `hr`, `removeformat`, `code`, `preview`, `fullscreen`, and `more`.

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

There is no field for extra data. Keep your own data elsewhere and look it up by `id`.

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

`name` is the friendly label in the lists. `value` is what gets inserted. Events include both.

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

`width` and `height` are the size on screen. The `image-remove` event sends the same object once the image is gone.

The `image-upload-error` event sends an `ImageUploadErrorEvent`:

```ts
interface ImageUploadErrorEvent {
    file: File;
    message: string;
}
```

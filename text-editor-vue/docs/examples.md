---
title: "Vue 3 Rich Text Editor Examples and Demos"
sidebar: false
aside: false
description: "Try live Vue 3 rich text editor examples and copy the code for v-model, custom toolbars, readonly mode, mentions, merge tags and image uploads."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/examples.md
</div>


<script setup lang="ts">
import { ref, useTemplateRef } from 'vue';
import type { EditorInit, EditorInstance, EditorTemplateItem, MentionItem, MergeTagItem } from '@erag/text-editor-vue';
import HeadlessDemo from './.vitepress/theme/components/HeadlessDemo.vue';
import { demoImageUpload } from './.vitepress/theme/components/demoImageUpload';

// Basic editor
const demo1Content = ref('<h2>Basic editor</h2><p>Edit this text. The HTML is bound with v-model.</p>');
const demo1Config: EditorInit = {
    placeholder: 'Start typing...',
};

// Custom toolbar
const demo2Content = ref('<h2>Custom toolbar</h2><p>A short toolbar and no menubar.</p>');
const demo2Config: EditorInit = {
    height: 240,
    menubar: false,
    toolbar:
        'undo redo | bold italic underline | lineheight alignment | ' +
        'bullist numlist checklist outdent indent | removeformat',
};

// Readonly and disabled
const demo3Content = ref('<p>Use the checkboxes above to try <strong>readonly</strong> and <strong>disabled</strong> mode.</p>');
const demo3Readonly = ref(false);
const demo3Disabled = ref(false);

// Template ref
const demo4Content = ref('<p>Click the buttons above to change this content from outside the editor.</p>');
const demo4Editor = useTemplateRef<EditorInstance>('demo4EditorRef');

function insertDemo4Greeting() {
    demo4Editor.value?.focus();
    demo4Editor.value?.insertHtml('<p><strong>Hello from the template ref!</strong> 👋</p>');
}

function clearDemo4() {
    demo4Editor.value?.clear();
}

// Mentions
const demo5Content = ref('<p>Type <strong>@</strong> to mention a team member.</p>');
const demo5Members: MentionItem[] = [
    { id: 1, label: 'Damon Cross', description: 'Senior Backend Developer', value: 'damon@example.com' },
    { id: 2, label: 'Ava Mitchell', description: 'Product Designer', value: 'ava@example.com' },
    { id: 3, label: 'Ethan Clark', description: 'Frontend Lead', value: 'ethan@example.com' },
];
const demo5Config: EditorInit = {
    height: 280,
    mentions: {
        enabled: true,
        debounce: 150,
        limit: 5,
        items: demo5Members,
    },
};

// Merge tags
const demo6Content = ref('<p>Dear <code>&#123;&#123;client.name&#125;&#125;</code>, your proposal <code>&#123;&#123;proposal.id&#125;&#125;</code> is ready.</p>');
const demo6Tags: MergeTagItem[] = [
    { name: 'Client name', value: 'client.name', group: 'Client details' },
    { name: 'Client email', value: 'client.email', group: 'Client details' },
    { name: 'Proposal ID', value: 'proposal.id', group: 'Proposal' },
    { name: 'Creation date', value: 'proposal.date', group: 'Proposal' },
];
const demo6Config: EditorInit = {
    height: 280,
    mergeTags: {
        enabled: true,
        items: demo6Tags,
    },
};

// Templates
const demo7Content = ref('<p>Click <strong>Templates</strong> in the menubar and pick one.</p>');
const demo7Templates: EditorTemplateItem[] = [
    {
        id: 'welcome-email',
        label: 'Welcome email',
        description: 'For new clients',
        content: '<h2>Welcome aboard!</h2><p>Dear customer, we are glad to have you with us.</p>',
    },
    {
        id: 'meeting-notes',
        label: 'Meeting notes',
        description: 'Agenda and action items',
        content: '<h2>Meeting notes</h2><h3>Agenda</h3><ul><li>Topic</li></ul><h3>Action items</h3><ul><li>Task and owner</li></ul>',
    },
];
const demo7Config: EditorInit = {
    height: 280,
    templates: {
        enabled: true,
        items: demo7Templates,
    },
};

// Image upload
const demo8Content = ref('<p>Click the <strong>Insert image</strong> button, then choose a file or drop one on the upload box.</p>');
const demo8Config: EditorInit = {
    height: 300,
    imagesUploadHandler: demoImageUpload,
};

// Everything together
const demo9Content = ref('<h2>Everything in one editor 🚀</h2><p>Type <strong>@</strong> to mention someone, type <code>&#123;&#123;</code> for a merge tag, or open <strong>Templates</strong> in the menubar.</p>');
const demo9Config: EditorInit = {
    height: 350,
    imagesUploadHandler: demoImageUpload,
    mentions: {
        enabled: true,
        items: demo5Members,
    },
    mergeTags: {
        enabled: true,
        items: demo6Tags,
    },
    templates: {
        enabled: true,
        items: [
            {
                id: 'invoice-cover',
                label: 'Invoice cover letter',
                description: 'Sent with a statement',
                content: '<p>Dear customer, please find your statement attached.</p>',
            },
        ],
    },
    toolbar:
        'undo redo | blocks fontfamily fontsize lineheight | ' +
        'bold italic underline strikethrough | forecolor backcolor | ' +
        'alignment | ' +
        'bullist numlist checklist outdent indent | link image media table | ' +
        'hr removeformat | code preview fullscreen',
};
</script>

# Vue 3 rich text editor examples

Try each editor under **Live Preview**, then open **Vue Code** to copy a complete component. If you haven't added the package yet, start with [installation](./installation.html).

- [Basic editor with v-model](#basic-editor-with-v-model)
- [Custom toolbar without a menubar](#custom-toolbar-without-a-menubar)
- [Readonly and disabled modes](#readonly-and-disabled-modes)
- [Control the editor with a template ref](#control-the-editor-with-a-template-ref)
- [Mentions autocomplete](#mentions-autocomplete)
- [Merge tags for placeholders](#merge-tags-for-placeholders)
- [Insert content templates](#insert-content-templates)
- [Image upload with progress](#image-upload-with-progress)
- [Headless editor with your own toolbar](#headless-editor-with-your-own-toolbar)
- [All features in one editor](#all-features-in-one-editor)

## Basic editor with v-model

The default editor, with a custom placeholder. The placeholder shows when the content is empty.

<DemoTab title="Basic editor">
<template #preview>
<ClientOnly>
  <Editor v-model="demo1Content" :init="demo1Config" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Hello World!</p>');
const init: EditorInit = {
    placeholder: 'Start typing...',
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

</template>
</DemoTab>

`placeholder` is an `init` option, not a prop. Set directly on `<Editor>`, it has no effect.

## Custom toolbar without a menubar

List the buttons you want in `toolbar`, and set `menubar: false`. More options are in [usage](./usage.html).

<DemoTab title="Custom toolbar">
<template #preview>
<ClientOnly>
  <Editor v-model="demo2Content" :init="demo2Config" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<h2>Custom toolbar</h2>');
const init: EditorInit = {
    height: 240,
    menubar: false,
    toolbar:
        'undo redo | bold italic underline | lineheight alignment | ' +
        'bullist numlist checklist outdent indent | removeformat',
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

</template>
</DemoTab>

## Readonly and disabled modes

`readonly` blocks editing but keeps actions such as preview and copy. `disabled` turns off the whole editor.

<DemoTab title="Readonly and disabled">
<template #preview>
<div style="margin-bottom: 1rem; display: flex; gap: 1.5rem; align-items: center; font-size: 0.9rem;">
  <label style="display: inline-flex; align-items: center; gap: 0.5rem; cursor: pointer;">
    <input v-model="demo3Readonly" type="checkbox" /> Readonly
  </label>
  <label style="display: inline-flex; align-items: center; gap: 0.5rem; cursor: pointer;">
    <input v-model="demo3Disabled" type="checkbox" /> Disabled
  </label>
</div>

<ClientOnly>
  <Editor
    v-model="demo3Content"
    :readonly="demo3Readonly"
    :disabled="demo3Disabled"
  />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Try both checkboxes.</p>');
const isReadonly = shallowRef(false);
const isDisabled = shallowRef(false);
</script>

<template>
    <label><input v-model="isReadonly" type="checkbox" /> Readonly</label>
    <label><input v-model="isDisabled" type="checkbox" /> Disabled</label>

    <Editor v-model="content" :readonly="isReadonly" :disabled="isDisabled" />
</template>
```

</template>
</DemoTab>

## Control the editor with a template ref

Call methods such as `focus()`, `insertHtml()` and `clear()` from your own buttons. All methods are in the [API reference](./api.html).

<DemoTab title="Template ref methods">
<template #preview>
<div style="margin-bottom: 1rem; display: flex; gap: 0.5rem;">
  <button
    type="button"
    style="padding: 0.4rem 0.8rem; font-size: 0.85rem; border-radius: 6px; background: var(--vp-c-brand-1); color: #fff; border: none; cursor: pointer;"
    @click="insertDemo4Greeting"
  >
    Insert greeting
  </button>
  <button
    type="button"
    style="padding: 0.4rem 0.8rem; font-size: 0.85rem; border-radius: 6px; background: var(--vp-c-bg-soft); color: var(--vp-c-text-1); border: 1px solid var(--vp-c-border); cursor: pointer;"
    @click="clearDemo4"
  >
    Clear
  </button>
</div>

<ClientOnly>
  <Editor ref="demo4EditorRef" v-model="demo4Content" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef, useTemplateRef } from 'vue';
import { Editor, type EditorInstance } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Initial content...</p>');
const editor = useTemplateRef<EditorInstance>('editor');

function insertGreeting(): void {
    editor.value?.focus();
    editor.value?.insertHtml(
        '<p><strong>Hello from the template ref!</strong> 👋</p>',
    );
}

function clearContent(): void {
    editor.value?.clear();
}
</script>

<template>
    <button type="button" @click="insertGreeting">Insert greeting</button>
    <button type="button" @click="clearContent">Clear</button>

    <Editor ref="editor" v-model="content" />
</template>
```

</template>
</DemoTab>

## Mentions autocomplete

Type `@` to open the list, and keep typing to filter it. The `mentions` object needs `enabled: true`. To load people from your server, see [mentions](./mentions.html).

<DemoTab title="Mentions">
<template #preview>
<ClientOnly>
  <Editor v-model="demo5Content" :init="demo5Config" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type MentionItem,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef(
    '<p>Type <strong>@</strong> to mention someone.</p>',
);

const teamMembers: MentionItem[] = [
    {
        id: 1,
        label: 'Damon Cross',
        description: 'Senior Backend Developer',
        value: 'damon@example.com',
    },
    {
        id: 2,
        label: 'Ava Mitchell',
        description: 'Product Designer',
        value: 'ava@example.com',
    },
];

const init: EditorInit = {
    height: 280,
    mentions: {
        enabled: true,
        debounce: 150,
        limit: 5,
        items: teamMembers,
    },
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

</template>
</DemoTab>

## Merge tags for placeholders

Type <code>&#123;&#123;</code> to get suggestions, or click **Merge tag** in the menubar to browse them in a side panel. Your server replaces the tags with real values later. See [merge tags](./merge-tags.html).

<DemoTab title="Merge tags">
<template #preview>
<ClientOnly>
  <Editor v-model="demo6Content" :init="demo6Config" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type MergeTagItem,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Dear customer, your proposal is ready.</p>');

const tags: MergeTagItem[] = [
    { name: 'Client name', value: 'client.name', group: 'Client details' },
    { name: 'Proposal ID', value: 'proposal.id', group: 'Proposal' },
];

const init: EditorInit = {
    height: 280,
    mergeTags: {
        enabled: true,
        items: tags,
    },
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

</template>
</DemoTab>

## Insert content templates

Click **Templates** in the menubar to preview ready-made content and insert it at the caret. See [templates](./templates.html) for groups and events.

<DemoTab title="Content templates">
<template #preview>
<ClientOnly>
  <Editor v-model="demo7Content" :init="demo7Config" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type EditorTemplateItem,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Pick a template...</p>');

const templates: EditorTemplateItem[] = [
    {
        id: 'welcome-email',
        label: 'Welcome email',
        description: 'For new clients',
        content:
            '<h2>Welcome aboard!</h2><p>Dear customer, we are glad to have you with us.</p>',
    },
];

const init: EditorInit = {
    height: 280,
    templates: {
        enabled: true,
        items: templates,
    },
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

</template>
</DemoTab>

## Image upload with progress

Click the image button, then choose a file or drop one on the upload box. Pasted images use the same handler. This demo has no server, so your image stays in this browser tab.

<DemoTab title="Image upload">
<template #preview>
<ClientOnly>
  <Editor v-model="demo8Content" :init="demo8Config" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type ImagesUploadHandler,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Add an image...</p>');

// Demo only: the returned address works in this browser tab only.
// In your app, send blobInfo.blob() to your server and return the image URL.
const uploadImage: ImagesUploadHandler = (blobInfo, progress) =>
    new Promise((resolve) => {
        let percent = 0;
        const timer = setInterval(() => {
            percent += 25;
            progress(percent);
            if (percent >= 100) {
                clearInterval(timer);
                resolve(URL.createObjectURL(blobInfo.blob()));
            }
        }, 150);
    });

const init: EditorInit = {
    height: 300,
    imagesUploadHandler: uploadImage,
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

</template>
</DemoTab>

If a pasted image fails to upload, the editor shows the error. It also emits `image-upload-error` with `{ file, message }`. For a real upload handler, see [image uploads](./image-upload.html).

## Headless editor with your own toolbar

`headless: true` removes the menubar, toolbar, status bar, border and padding. You write the buttons in the `#controls` slot. Read the [headless guide](./headless.html) for all commands.

<DemoTab title="Headless editor">
<template #preview>
<ClientOnly>
  <HeadlessDemo />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorCommandName,
    type EditorInit,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

interface ToolbarButton {
    command: EditorCommandName;
    label: string;
}

const content = shallowRef(
    '<p>This toolbar is plain HTML, not part of the editor. Select some text and try the buttons.</p>',
);

const init: EditorInit = {
    headless: true,
    placeholder: 'Write something...',
};

const buttons: ToolbarButton[] = [
    { command: 'bold', label: 'Bold' },
    { command: 'italic', label: 'Italic' },
    { command: 'bullist', label: 'Bullet list' },
    { command: 'undo', label: 'Undo' },
    { command: 'redo', label: 'Redo' },
];
</script>

<template>
    <div class="my-editor">
        <Editor v-model="content" :init="init" aria-label="Headless editor demo">
            <template #controls="{ runCommand, isActive, canRun, openDialog }">
                <div class="my-toolbar" role="toolbar" aria-label="Formatting">
                    <button
                        v-for="button in buttons"
                        :key="button.command"
                        type="button"
                        :aria-pressed="isActive(button.command)"
                        :disabled="!canRun(button.command)"
                        @mousedown.prevent
                        @click="runCommand(button.command)"
                    >
                        {{ button.label }}
                    </button>
                    <button
                        type="button"
                        @mousedown.prevent
                        @click="openDialog('link')"
                    >
                        Link
                    </button>
                </div>
            </template>
        </Editor>
    </div>
</template>

<style scoped>
.my-editor {
    border: 1px solid #d4d4d8;
    border-radius: 8px;
}

.my-editor:focus-within {
    border-color: #0f766e;
}

.my-editor :deep(.erag-editor__content) {
    min-height: 160px;
    padding: 16px;
}

.my-toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
    padding: 8px;
    border-bottom: 1px solid #d4d4d8;
}

.my-toolbar button {
    padding: 4px 10px;
    border-radius: 6px;
    font-size: 0.85rem;
}

.my-toolbar button:hover:not(:disabled) {
    background: #f4f4f5;
}

.my-toolbar button:focus-visible {
    outline: 2px solid #0f766e;
}

.my-toolbar button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
}

.my-toolbar button[aria-pressed='true'] {
    color: #0f766e;
    background: #ccfbf1;
}
</style>
```

</template>
</DemoTab>

## All features in one editor

Mentions, merge tags, templates, image upload and a full toolbar together.

<DemoTab title="All features">
<template #preview>
<ClientOnly>
  <Editor v-model="demo9Content" :init="demo9Config" />
</ClientOnly>
</template>

<template #code>

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type ImagesUploadHandler,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<h2>Everything in one editor 🚀</h2>');

// Demo only. Send the file to your server and return the image URL.
const uploadImage: ImagesUploadHandler = async (blobInfo, progress) => {
    progress(100);
    return URL.createObjectURL(blobInfo.blob());
};

const init: EditorInit = {
    height: 350,
    imagesUploadHandler: uploadImage,
    mentions: {
        enabled: true,
        items: [
            { id: 1, label: 'Damon Cross', value: 'damon@example.com' },
            { id: 2, label: 'Ava Mitchell', value: 'ava@example.com' },
        ],
    },
    mergeTags: {
        enabled: true,
        items: [
            { name: 'Client name', value: 'client.name', group: 'Client' },
            { name: 'Proposal ID', value: 'proposal.id', group: 'Proposal' },
        ],
    },
    templates: {
        enabled: true,
        items: [
            {
                id: 'invoice-cover',
                label: 'Invoice cover letter',
                description: 'Sent with a statement',
                content:
                    '<p>Dear customer, please find your statement attached.</p>',
            },
        ],
    },
    toolbar:
        'undo redo | blocks fontfamily fontsize lineheight | ' +
        'bold italic underline strikethrough | forecolor backcolor | ' +
        'alignment | bullist numlist checklist outdent indent | ' +
        'link image media table | hr removeformat | code preview fullscreen',
};
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

</template>
</DemoTab>

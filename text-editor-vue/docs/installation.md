---
title: "Installing the Vue 3 Text Editor"
description: "Install @erag/text-editor-vue with npm, pnpm or yarn, meet the Vue 3.5+ peer requirement, and load its stylesheet from main.ts or a script setup SFC."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/installation.md
</div>


# Installing @erag/text-editor-vue in Vue 3

Getting `@erag/text-editor-vue` into a Vue 3 project takes three steps: install the package, import its stylesheet, and import `Editor` into the single-file component where you bind content with `v-model`. New to the package? The [introduction](./introduction.html) covers how it works before you start.

## Install Package

::: code-group

```bash [npm]
npm install @erag/text-editor-vue
```

```bash [pnpm]
pnpm add @erag/text-editor-vue
```

```bash [yarn]
yarn add @erag/text-editor-vue
```

:::

### Peer Dependencies

Ensure your project has Vue 3 installed:

```json
{
    "peerDependencies": {
        "vue": ">=3.5.0 <4"
    }
}
```

The package itself requires Node.js 24 or newer for local development, building, and publishing:

```bash
node --version
# v24.0.0 or newer
```

Node.js is not used by the editor at browser runtime. You need Node.js 24 only to work on the package source; see the [contributing guide](./contributing.html).

---

## Import Stylesheet

The component requires its package stylesheet for toolbar layout, menus, dialogs, mentions, merge tags, image resize handles, and the built-in light/dark theme tokens.

Import the CSS stylesheet once in your main application entry point (e.g., `main.ts`, `app.ts`, or layout file):

```ts
import '@erag/text-editor-vue/style.css';
```

The stylesheet follows `prefers-color-scheme: dark` by default with a black editor surface. To control the theme yourself, add `class="dark"`, `data-theme="dark"`, or `data-theme="light"` to the document's `<html>` element. See [CSS customization](/css-customization.html#dark-mode) for palette overrides.

Alternatively, you can import it directly inside your Vue component `<script setup>`:

```vue
<script setup lang="ts">
import { Editor } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';
</script>
```

A first component only needs a ref bound with `v-model`:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Hello</p>');
</script>

<template>
    <Editor v-model="content" />
</template>
```

---

## CSS reset compatibility

If your application uses a CSS reset, list markers inside standard lists (`<ul>`, `<ol>`) might normally be hidden.

`@erag/text-editor-vue` includes scoped marker and indentation styles inside `.erag-editor`, ensuring list items and numbers render cleanly without conflicts.

With the editor on the page, continue with the [examples](./examples.html) or look up props and events in the [API reference](./api.html).

::: tip Related guide
[Nuxt rich text editor](https://erag.in/blog/nuxt-rich-text-editor.html) sets the editor up in Nuxt with `<ClientOnly>`, `v-model` and a server route that sanitizes the HTML.
:::

---
title: "Install the Vue 3 Rich Text Editor with npm or pnpm"
description: "Install the @erag/text-editor-vue rich text editor with npm, pnpm or yarn, import its stylesheet, and add your first Vue 3 editor with v-model."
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


# Install the Vue 3 rich text editor

Setup takes three steps: install `@erag/text-editor-vue`, import its stylesheet once, and add `<Editor>` to a component. New here? The [introduction](./introduction.html) shows what the editor can do.

::: tip These docs follow the latest code
A few things described here arrive with the next release after 1.3.0, such as [headless mode](./headless.html) and the `image-upload-error` event. Run `npm ls @erag/text-editor-vue` to see your version.
:::

## Requirements

- **Vue 3.5 or newer**, below 4. Vue is the only peer dependency.
- **A bundler such as Vite.** The package ships as ES modules, so load it with `import`, not `require()`.

::: details Do I need Node.js 24?
Only to work on the package source, as the [contributing guide](./contributing.html) explains. The editor does not use Node.js in the browser.

The package does list Node.js 24 in its `engines` field. On an older version, npm prints an `EBADENGINE` warning and still installs. Yarn 1 stops unless you add `--ignore-engines`.
:::

## Install the package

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

## Import the stylesheet

The editor needs its stylesheet for the toolbar, menus, dialogs and themes. Import it once in your entry file, such as `main.ts` or `app.ts`:

```ts
import '@erag/text-editor-vue/style.css';
```

You can also import it in the component that uses the editor, as in the next example.

## Add the editor to a component

Bind a ref with `v-model`:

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

You should now see the full editor with "Hello" in it.

## Light and dark mode

The editor follows the operating system's light or dark setting. To choose the theme yourself, set one of these on the `<html>` element:

| Theme | Set on `<html>`                       |
| ----- | ------------------------------------- |
| Dark  | `class="dark"` or `data-theme="dark"` |
| Light | `data-theme="light"`                  |

If your site has its own theme switch, set `data-theme="light"` for light mode. Removing the `dark` class is not enough when the operating system is dark.

To change the colors, see [CSS customization](/css-customization.html#dark-mode).

## CSS resets and list styles

CSS resets often remove bullets and numbers from lists. The editor's stylesheet restores them inside the editor, so you don't need to do anything there.

These styles only apply inside the editor. Where you show the saved HTML on a page, add your own list styles.

## Nuxt and server-side rendering

In Nuxt, wrap the editor in `<ClientOnly>`. The [Nuxt rich text editor](https://erag.in/blog/nuxt-rich-text-editor.html) guide covers that setup, `v-model`, and a server route that sanitizes the HTML.

## Next steps

- Choose a toolbar and call editor methods in [usage](./usage.html).
- Copy a working component from the [examples](./examples.html).
- Look up props and events in the [API reference](./api.html).

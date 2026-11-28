---
title: "Installation and Plugin Setup"
description: "Install @erag/vue-toastification via npm, yarn, or pnpm, import default stylesheet, and register the global toast plugin in Vue 3."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/installation.md
</div>

# Installation

Get started with `@erag/vue-toastification` in your Vue 3 application. One package gives you toast notifications and promise-based confirmation modals, so you don't need a second library for "Are you sure?" dialogs.

## When to use it

Use this package when you want short, non-blocking messages (saved, failed, session expiring) and simple confirm or cancel dialogs in a Vue 3 app, written with the Composition API. It fits plain Vite apps as well as Laravel apps that use Inertia with Vue. It does not support Vue 2.

## Peer Dependencies

The package has a single peer dependency: **Vue 3** (`vue` `^3.0.0` in `package.json`). It has **zero runtime dependencies** and uses scoped CSS classes to avoid conflicts. The current release on npm is `1.1.4`.

## Installation via package managers

Install the package into your project:

::: code-group
```bash [npm]
npm install @erag/vue-toastification
```
```bash [yarn]
yarn add @erag/vue-toastification
```
```bash [pnpm]
pnpm add @erag/vue-toastification
```
:::

## What the package contains

| Export path | File | Used for |
| ----------- | ---- | -------- |
| `@erag/vue-toastification` | `dist/vue-toastification.js` (ES module) | `import` in Vite and other bundlers |
| `@erag/vue-toastification` | `dist/vue-toastification.umd.cjs` | `require()` |
| `@erag/vue-toastification` | `dist/index.d.ts` | TypeScript types |
| `@erag/vue-toastification/dist/style.css` | `dist/style.css` | The toast and modal styles |

The stylesheet is a separate file. Import it once in your entry file, as shown in the [Setup Guide](./setup.html).

## A minimal working example

```typescript
// main.ts
import { createApp } from 'vue'
import App from './App.vue'
import ToastPlugin, { useToast } from '@erag/vue-toastification'
import '@erag/vue-toastification/dist/style.css'

createApp(App).use(ToastPlugin).mount('#app')

useToast().success('The app has started.')
```

A green toast with the title **Success** and the text "The app has started." slides in at the bottom-right corner and closes itself after about 4.5 seconds.

## Common mistakes

- **Toasts appear without colors or layout.** The stylesheet import is missing. Add `import '@erag/vue-toastification/dist/style.css'`.
- **Nothing shows up at all.** The plugin was never registered with `app.use()`. The composables work without it, but nothing renders the toasts.
- **`document is not defined` during server-side rendering.** The plugin adds its containers to `document.body` when it is installed, so register it only in the browser.
- **Installing in a Vue 2 project.** The peer dependency is Vue 3 only.

## Next steps

Once the package is installed, proceed to the [Setup Guide](./setup.html) to register the plugin in your application, then read [Toast Usage](./toast-usage.html) and [Confirmation Modals](./modal-usage.html).

::: tip Related guide
[Migrating from vue-toastification to Vue 3](https://erag.in/blog/vue-toastification-vue-3-migration.html) maps the old package's options and calls to this one.
:::

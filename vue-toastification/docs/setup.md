---
title: "Application Setup and Config"
description: "Register the Vue Toastification plugin in main.ts, import its stylesheet, set the default toast position, and use $toast in Options API components."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/setup.md
</div>

# Application Setup

Register the `@erag/vue-toastification` plugin once in your application entry file. The plugin does three things when it is installed: it adds the toast and modal containers to the page, sets the default toast position, and exposes `$toast` to Options API components. If you have not added the package yet, start with [Installation](./installation.html).

## Registering the Plugin

Import the plugin and its styles inside your `main.ts` or `main.js` file:

```typescript
import { createApp } from 'vue'
import App from './App.vue'

// 1. Import the plugin and its stylesheet
import ToastPlugin from '@erag/vue-toastification'
import '@erag/vue-toastification/dist/style.css'

const app = createApp(App)

// 2. Use the plugin with optional options
app.use(ToastPlugin, {
  position: 'bottom-right' // Default position for all toasts
})

app.mount('#app')
```

## What `app.use()` does

1. Creates `<div id="erag-toast-container">` at the end of `document.body` and renders the toast list into it.
2. Creates `<div id="erag-modal-container">` and renders the confirmation modal into it.
3. If you passed `position`, calls `setPosition()` with it.
4. Sets `app.config.globalProperties.$toast` to the object returned by `useToast()`.

Each container is only created if an element with that `id` does not exist yet, so a second app on the same page reuses the first one's containers.

## Configuration Options

When calling `app.use(ToastPlugin, options)`, you can pass the following settings:

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `position` | `ToastPosition` | `'bottom-right'` | Global default layout location for toasts. |

This is the only plugin option. Durations, titles and modal labels are set per call, as shown in [Toast Usage](./toast-usage.html) and [Confirmation Modals](./modal-usage.html).

### Available Positions

The following positions are supported globally:
- `top-left`
- `top-center`
- `top-right`
- `bottom-left`
- `bottom-center`
- `bottom-right`

## With Inertia and Vue

In a Laravel app that uses Inertia, register the plugin in the `setup` callback of `createInertiaApp`:

```typescript
import { createApp, h } from 'vue'
import { createInertiaApp } from '@inertiajs/vue3'
import ToastPlugin from '@erag/vue-toastification'
import '@erag/vue-toastification/dist/style.css'

createInertiaApp({
  // ...your resolve option
  setup({ el, App, props, plugin }) {
    createApp({ render: () => h(App, props) })
      .use(plugin)
      .use(ToastPlugin, { position: 'top-right' })
      .mount(el)
  },
})
```

## Options API

Components written with the Options API can use `this.$toast`:

```typescript
export default {
  methods: {
    save() {
      this.$toast.success('Settings saved.')
    },
  },
}
```

The package does not add a type declaration for `$toast`, so in TypeScript `this.$toast` is not typed. Use `useToast()` in `<script setup>` for full types.

## Common mistakes

- **Passing other options**, such as a default duration. `PluginOptions` only has `position`, and anything else is ignored.
- **Registering the plugin during server-side rendering.** It needs `document`. With Inertia SSR, only call `app.use(ToastPlugin)` when the code runs in the browser.
- **Passing an invalid position.** The value becomes part of a CSS class (`erag-top-right`), so a typo puts the toasts in the wrong place.

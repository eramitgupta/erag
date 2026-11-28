---
title: "Core Features and Animations"
description: "What @erag/vue-toastification includes: four toast types, six positions, a progress layer, promise-based confirm modals, and erag- prefixed CSS."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/features.md
</div>

# Package Features

A walkthrough of what `@erag/vue-toastification` includes, based on its source, and what it leaves out. Use this page to check whether the package fits your app before you [install it](./installation.html).

## Core Features

- **Vue 3 Composition API**: Two composables, `useToast` and `useModal` (also exported as `useConfirmation`), that you call inside `<script setup>`.
- **Promise-based confirmations**: `confirm()` returns a `Promise<boolean>`, so you write `await` instead of callbacks.
- **CSS transitions**: Toasts slide up and fade in when they appear, and the confirmation modal fades in and out.
- **TypeScript types**: `ToastType`, `ToastPosition`, `ToastItem`, `PluginOptions`, `ModalType` and `ModalOptions` are exported, and the build ships `index.d.ts`.
- **Zero third-party dependencies**: Vue 3 is the only peer dependency. See [Installation](./installation.html) to add the package.
- **Scoped CSS prefixes**: Scoped using `erag-` class namespaces to prevent framework interference.

## Quick example

```typescript
import { useToast, useModal } from '@erag/vue-toastification'

const toast = useToast()
const modal = useModal()

if (await modal.confirm({ title: 'Publish post?', message: 'It will be visible to everyone.', type: 'success' })) {
  toast.success('Post published.')
}
```

---

## Toast Specifics

- **Four types**: `success` (green), `error` (red), `warning` (orange) and `info` (blue), each with its own white SVG icon.
- **Six positions**: `top-left`, `top-center`, `top-right`, `bottom-left`, `bottom-center` and `bottom-right`. One container holds every toast, so the position applies to all of them.
- **Progress layer**: A light layer fills the toast from left to right over its duration, so users can see when it will close.
- **Single-Line Auto-Formatting**: If a toast has only a message without a header, the CSS classes adjust the padding so the text stays centered.
- **Auto-Dismiss Timers**: Each toast closes itself after its duration (4500 ms by default), and its timer is cleared when it is removed early with the × button.

## Modal Specifics

- **Blurred backdrop**: The overlay uses a semi-transparent black background with `backdrop-filter: blur(2px)`.
- **Four types**: `info`, `success`, `warning` and `danger` set the icon, its color, and the confirm button class (`erag-btn-info`, `erag-btn-danger`, and so on).
- **Custom icon**: Pass an SVG string as `icon` to replace the built-in one.
- **Responsive Sizing Bounds**: The modal wrapper scales dynamically down on mobile devices (`width: 90%`), with a clean maximum bound (`max-width: 450px`) on desktop.

---

## What it does not do

Knowing the limits saves time later:

- Toasts do not pause on hover, and a toast cannot stay open until it is closed by hand. A duration of `0` closes it at once.
- There is no limit on how many toasts stack up.
- Title and message are plain text. HTML is shown as typed.
- The modal closes only through its two buttons, not with Escape or a backdrop click, and only one modal can be open at a time.
- There is no built-in dark theme. You can restyle everything with CSS, as shown in [CSS and Styling](./styling.html).
- The plugin needs `document`, so it must be registered in the browser, not during server-side rendering.

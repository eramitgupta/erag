---
layout: home
title: "Vue Toastification - Toast and Modal Library for Vue 3"
titleTemplate: false
description: "Lightweight, high-performance toast notifications and promise-based confirmation modals for Vue 3 with smooth animations and Composition API."
hero:
  name: '@erag/vue-toastification'
  text: 'Lightweight Toast and Modal Library for Vue 3'
  tagline: 'Trigger clean, non-blocking toast notifications and await confirmation dialog decisions natively with a clean promise-based API.'
  image:
    src: /vue-toastification.svg?v=1
    alt: Vue Toastification Logo
  actions:
    - theme: brand
      text: Get Started
      link: /installation.html
    - theme: alt
      text: View Playground
      link: /playground.html

features:
  - icon: '✦'
    title: 'Vue 3 Composition API'
    details: 'Trigger toasts and confirm dialogs smoothly using clean useToast() and useModal() reactive composable hooks.'
  - icon: '↹'
    title: 'Promise-based Modals'
    details: 'Await modal confirmation decisions directly in async functions using simple promise returns without messy callbacks.'
  - icon: '≈'
    title: 'Smooth Animations'
    details: 'Toasts slide up and fade in with a short spring curve, and the confirmation modal fades in and out.'
  - icon: '⌗'
    title: 'Scoped CSS isolation'
    details: 'All library layout classes are prefixed with erag- to prevent styling conflicts with Tailwind, Bootstrap, etc.'
  - icon: '⌥'
    title: 'Customizable settings'
    details: 'Set a global position, then adjust durations, titles, confirm/cancel labels and modal types per call.'
  - icon: '✓'
    title: 'Zero dependencies'
    details: 'Maintains an extremely small package size and relies strictly on native Vue 3 rendering trees.'
  - icon: '☼'
    title: 'Dynamic SVG Icons'
    details: 'Auto-resolves and injects optimized type-matched vector icons for success, warning, error, and info states.'
  - icon: '⛨'
    title: 'Responsive Blur Overlays'
    details: 'Glassmorphic modal backdrops using CSS filter blurs that adapt cleanly from desktop to mobile screens.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/index.md
</div>

<div class="home-container">

## Quick Showcase and Code Examples

Get up and running with `@erag/vue-toastification` in seconds. Check out the core code structures below to see how to initialize, notify, and await modal decisions. The [installation guide](./installation.html) has the npm, yarn and pnpm commands.

::: code-group
```typescript [1. Global Registration]
import ToastPlugin from '@erag/vue-toastification'
import '@erag/vue-toastification/dist/style.css'

app.use(ToastPlugin, {
  position: 'bottom-right'
})
```

```typescript [2. Triggering Toasts]
import { useToast } from '@erag/vue-toastification'

const { success, error } = useToast()

success('Changes saved!', 'Success')
error('Something went wrong.', 'Error')
```

```typescript [3. Awaiting Modals]
import { useModal } from '@erag/vue-toastification'

const modal = useModal()

const confirmed = await modal.confirm({
  title: 'Delete Resource?',
  message: 'This is permanent.',
  type: 'danger'
})
```
:::

## Frequently Asked Questions

::: details Why use this package over standard vue-toastification libraries?
Unlike other heavy notification libraries, `@erag/vue-toastification` combines both non-blocking toasts and interactive promise-based modal dialogs in a single lightweight package with zero external dependencies and complete typescript integration. See the full list of [package features](./features.html).
:::

::: details How does the Promise-based modal system function?
When you trigger `modal.confirm()`, the library mounts a confirmation overlay and returns a native JS Promise. Clicking 'Confirm' resolves the promise to `true`, and clicking 'Cancel' resolves it to `false`. This allows you to write clean, linear async/await logic directly in your script setup.
:::

::: details Are layout positions fully configurable?
Yes. You can specify a default global position (e.g. `bottom-right`, `top-center`) during plugin setup, and change it later with `setPosition()` or the `position` argument of a toast. All toasts share one container, so a new position applies to every toast on screen and to the ones after it.
:::

::: details How is style contamination prevented?
All CSS layout selectors used by the package are strictly prefixed with `erag-` and scoped to the package components. Importing the stylesheet won't override your Tailwind, Bootstrap or custom styles. To restyle the package, see [CSS and Styling](./styling.html).
:::

::: details Which Vue versions are supported?
Vue 3 only. The package lists `vue` `^3.0.0` as its single peer dependency. It does not work with Vue 2.
:::

::: details Can a toast stay open until the user closes it?
No. Every toast closes after its duration, which is 4500 ms by default. Passing `0` closes it at once, so pass a long duration, such as `60000`, if a message should stay for a while. The × button closes any toast early.
:::

::: details Does it work with server-side rendering?
Register the plugin in the browser only. When it is installed it creates its containers in `document.body`, which does not exist on the server.
:::

</div>

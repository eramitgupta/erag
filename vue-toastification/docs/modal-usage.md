---
title: "Promise Confirmation Modals"
description: "Trigger interactive, async confirmation dialog modals in Vue 3 using the useModal composable for destructive actions and user decisions."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/modal-usage.md
</div>

# Confirmation Modals

Trigger interactive, promise-based confirmation dialog overlays using the `useModal` (or `useConfirmation`) composable hooks. Both names export the same function. Use a modal when the user must decide before your code continues, for example before deleting a record or leaving a page with unsaved changes. For feedback that needs no answer, use a [toast](./toast-usage.html).

## Awaiting Confirmations

Unlike traditional modal dialog frameworks that require template markup registration or reactive state handlers, `@erag/vue-toastification` confirmation dialogs return a **Promise** that resolves to `true` (Confirmed) or `false` (Cancelled).

This allows you to pause code execution using `await` directly inside your business logic. The modal itself is rendered once by the plugin, so you don't add any component to your template. The backdrop blur, button variants and mobile sizing are listed under [modal features](./features.html#modal-specifics).

## Options

| Option | Type | Default | Notes |
| ------ | ---- | ------- | ----- |
| `title` | `string` | required | Heading, plain text |
| `message` | `string` | required | Body text, plain text |
| `confirmText` | `string` | `'Confirm'` | Label of the colored button |
| `cancelText` | `string` | `'Cancel'` | Label of the white button |
| `type` | `'info' \| 'success' \| 'warning' \| 'danger'` | `'info'` | Color of the icon and the confirm button |
| `icon` | `string` | built-in SVG for the type | An SVG or HTML string shown in the icon circle |

## Destructive Actions (Danger Modals)

Pass `type: 'danger'` to apply visual warnings and render a red confirmation button for destructive actions like data deletion:

```vue
<script setup lang="ts">
import { useModal, useToast } from '@erag/vue-toastification'

const modal = useModal()
const toast = useToast()

const handleDelete = async () => {
  // Logic pauses here until the overlay resolves
  const isConfirmed = await modal.confirm({
    title: 'Delete user account?',
    message: 'Are you sure? This action is permanent and cannot be undone.',
    confirmText: 'Deactivate Account',
    cancelText: 'Cancel',
    type: 'danger'
  })

  if (isConfirmed) {
    // User clicked confirm
    toast.success('Account deactivated.', 'Completed')
  } else {
    // User clicked cancel
    toast.info('Deactivation cancelled.', 'System')
  }
}
</script>

<template>
  <button @click="handleDelete">Delete Account</button>
</template>
```

When `confirm()` runs, a dimmed, slightly blurred backdrop covers the page and a white dialog appears in the center with a red warning icon, the title, the message, and the two buttons. The dialog closes as soon as either button is clicked, and the promise resolves.

## Standard Modal Settings

You can customize titles, button labels, messages, and icons:

```typescript
const ok = await modal.confirm({
  title: 'Unsaved Changes',
  message: 'You have unsaved form data. Do you want to exit without saving?',
  confirmText: 'Discard Changes',
  cancelText: 'Keep Editing',
  type: 'warning'
})
```

## Common mistakes

- **Options carry over between calls.** Each call merges your options into the ones from the previous call. If one dialog used `type: 'danger'`, `confirmText: 'Delete'` or a custom `icon`, the next dialog keeps them unless you pass new values. Pass `type`, `confirmText` and `cancelText` on every call to be safe.
- **Opening a second dialog before the first is answered.** There is only one modal. The second call replaces the content, and the first promise never resolves, so code awaiting it stops there.
- **Expecting Escape or a backdrop click to cancel.** Only the two buttons close the dialog.
- **Passing user input as `icon`.** The icon string is inserted as raw HTML. Only pass markup you wrote yourself. `title` and `message` are plain text and safe.
- **Forgetting `await`.** Without it you get a `Promise`, which is always truthy in an `if`.

See the [API Reference](./api.html) for the full `useModal()` return value.

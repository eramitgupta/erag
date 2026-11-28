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

Trigger interactive, promise-based confirmation dialog overlays using the `useModal` (or `useConfirmation`) composable hooks.

## Awaiting Confirmations

Unlike traditional modal dialog frameworks that require template markup registration or reactive state handlers, `@erag/vue-toastification` confirmation dialogs return a **Promise** that resolves to `true` (Confirmed) or `false` (Cancelled).

This allows you to pause code execution using `await` directly inside your business logic! The backdrop blur, button variants and mobile sizing are listed under [modal features](./features.html#modal-specifics).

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

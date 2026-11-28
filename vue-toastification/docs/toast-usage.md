---
title: "useToast Composable Usage"
description: "Trigger success, error, warning, and info toasts inside Vue 3 script setup components with the lightweight useToast Composition API hook."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/toast-usage.md
</div>

# Toast Usage

Trigger non-blocking toast notifications inside your Vue 3 components using the `useToast` hook. Use a toast for short feedback that should not stop the user, such as "Saved" or "Upload failed". If the user has to make a choice before you continue, use a [confirmation modal](./modal-usage.html) instead.

## Basic Usage

Import `useToast` and call the helper methods corresponding to the four default alert states. Each type gets its own icon, as described in [Toast Specifics](./features.html#toast-specifics):

```vue
<script setup lang="ts">
import { useToast } from '@erag/vue-toastification'

const { success, error, warning, info } = useToast()

const showToasts = () => {
  // Green success alert
  success('Profile information has been updated.', 'Good Job')

  // Red error alert
  error('Connection to the server failed.', 'Error')

  // Orange warning alert
  warning('Your login session will expire in 2 minutes.', 'Warning')

  // Blue info alert
  info('New product features have been unlocked.', 'Info')
}
</script>

<template>
  <button @click="showToasts">Show Notifications</button>
</template>
```

## API Method Signatures

All toast trigger functions (`success`, `error`, `warning`, `info`) use the following signature:

```typescript
success(message: string, title?: string, duration?: number, position?: ToastPosition)
```

| Argument | Default |
| -------- | ------- |
| `title` | `'Success'`, `'Error'`, `'Warning'` or `'Info'`, matching the method |
| `duration` | `4500` milliseconds |
| `position` | the current global position |

The methods return nothing. Toasts stack in the container in the order they were created.

## A full example: saving a form

```vue
<script setup lang="ts">
import { ref } from 'vue'
import { useToast } from '@erag/vue-toastification'

const toast = useToast()
const name = ref('')
const saving = ref(false)

const save = async () => {
  saving.value = true

  try {
    const response = await fetch('/api/profile', {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: name.value }),
    })

    if (!response.ok) {
      toast.error('Please check the form and try again.', 'Not saved')
      return
    }

    toast.success('Your profile was updated.')
  } catch {
    toast.error('You seem to be offline.', 'Network error', 8000)
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <input v-model="name" />
  <button :disabled="saving" @click="save">Save</button>
</template>
```

On success, a green toast titled **Success** appears in the default corner. A light bar fills the toast from left to right over its duration, then it closes. The × button closes it early.

## Overriding Duration and Position

You can pass custom timeout duration in milliseconds or layout positioning to override global settings:

```typescript
const { success, setPosition } = useToast()

const triggerAlert = () => {
  // Show a success toast at top-center for 10 seconds
  success(
    'File exported successfully!',
    'Success',
    10000,
    'top-center'
  )
}

// Change where all toasts appear from now on
setPosition('top-left')
```

Pass `undefined` as the duration to keep the default while setting a position.

## Dynamic API Casting

If you receive the toast status directly from an API response (e.g. `'success'` or `'error'`), you can invoke the matching toast method dynamically using bracket notation:

```typescript
import { useToast, type ToastType } from '@erag/vue-toastification'

const toast = useToast()

const handleResponse = (apiResponse: { status: string; message: string }) => {
  const type = apiResponse.status as ToastType

  // Dynamically calls toast.success() or toast.error()
  toast[type](apiResponse.message, 'System Alert')
}
```

`useToast()` also returns `show(type, title, message, duration?, position?)`. Note that `show()` takes the **title before the message**, the reverse of the four helpers.

## Common mistakes

- **Expecting a per-toast position.** There is one container. A `position` argument moves it, so every toast on screen, and every later toast, uses the new corner until you change it again.
- **Passing `0` to keep a toast open.** Each toast closes after its duration, and `0` closes it straight away. Pass a long duration instead.
- **Passing HTML in the message.** Title and message are rendered as plain text, so tags are shown as typed.
- **An empty title.** Pass `''` as the title to show only the message. The toast then uses a single-line layout.
- **Unknown type in dynamic calls.** `toast[type]` only exists for `success`, `error`, `warning` and `info`. Check the value before calling it.

See the [API Reference](./api.html) for every returned function.

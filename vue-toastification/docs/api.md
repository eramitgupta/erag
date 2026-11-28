---
title: "useToast and useModal API Reference"
description: "API reference for @erag/vue-toastification: useToast and useModal return values, argument order, defaults, ModalOptions and exported TypeScript types."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/api.md
</div>

# API Reference

Detailed type contracts and function signatures for `@erag/vue-toastification`, taken from the package source. Use this page when you need an exact argument order, a default value, or a type name. For guided examples, see [Toast Usage](./toast-usage.html) and [Confirmation Modals](./modal-usage.html).

## Exports

```typescript
import ToastPlugin, { useToast, useModal, useConfirmation } from '@erag/vue-toastification'
import type {
  ToastType,
  ToastPosition,
  ToastItem,
  PluginOptions,
  ModalType,
  ModalOptions,
} from '@erag/vue-toastification'
```

| Export | What it is |
| ------ | ---------- |
| `ToastPlugin` (default) | The Vue plugin. Register it with `app.use(ToastPlugin, options)`, see [Setup](./setup.html). |
| `useToast` | Composable for toasts |
| `useModal` / `useConfirmation` | The same composable under two names, for the confirmation modal |

## useToast()

A composable hook returning triggers for non-blocking notifications. Every call returns functions that work on one shared list, so toasts from any component appear in the same container.

### Function Signatures

- **`success(message, title?, duration?, position?)`**
- **`error(message, title?, duration?, position?)`**
- **`warning(message, title?, duration?, position?)`**
- **`info(message, title?, duration?, position?)`**
- **`show(type, title, message, duration?, position?)`** (title comes before message here)
- **`setPosition(position)`**
- **`remove(id)`**
- **`state`**: the reactive `{ toasts: ToastItem[], position: ToastPosition }` object

### Argument Types

| Parameter | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `message` | `string` | *Required* | Main body text, shown as plain text. |
| `title` | `string` | The type name | `'Success'`, `'Error'`, `'Warning'` or `'Info'`. Pass `''` for no title. |
| `duration` | `number` | `4500` | Time in milliseconds before the toast closes. `0` closes it at once, so use a large number for a long-lived toast. |
| `position` | `ToastPosition` | *Global Value* | Moves the shared container. It also applies to all later toasts. |

The trigger functions return `undefined`, not the toast id. Ids are numbers that start at `0` and go up by one. To remove a toast from code, read its id from `state.toasts`:

```typescript
const toast = useToast()

toast.info('Uploading…', 'Please wait', 60000)
const uploadToastId = toast.state.toasts[toast.state.toasts.length - 1].id

// later
toast.remove(uploadToastId)
```

`remove()` does nothing if the id is no longer in the list.

---

## useModal() / useConfirmation()

A composable hook returning controls for interactive confirm overlay dialogs.

### `confirm(options)`

Returns a `Promise<boolean>` which resolves when the user interacts with the buttons: `true` for the confirm button, `false` for the cancel button.

```typescript
const modal = useModal()
const confirmed: boolean = await modal.confirm(options)
```

### `ModalOptions` Properties

| Property | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `title` | `string` | *Required* | Bold heading. |
| `message` | `string` | *Required* | Main details copy. |
| `confirmText` | `string` | `'Confirm'` | Action button label. |
| `cancelText` | `string` | `'Cancel'` | Cancel button label. |
| `type` | `'info' \| 'success' \| 'warning' \| 'danger'` | `'info'` | Icon and confirm button color. |
| `icon` | `string` | Built-in SVG for the type | Raw SVG or HTML for the icon circle. |

Options you leave out keep the value from the previous `confirm()` call, not the default.

### Other returned values

The composable also returns what the built-in modal component uses:

| Name | What it does |
| ---- | ------------ |
| `state` | Reactive `{ isOpen, options }` |
| `handleAction(value)` | Closes the modal and resolves the open promise with `value`. `handleAction(false)` acts like Cancel. |
| `currentType` | Computed class names for the current type |
| `resolvedIcon` | Computed icon string: your `icon`, or the default for the type |

---

## Types

```typescript
type ToastType = 'success' | 'error' | 'warning' | 'info'
type ToastPosition = 'top-left' | 'top-center' | 'top-right' | 'bottom-left' | 'bottom-center' | 'bottom-right'
interface ToastItem { id: number; type: ToastType; title: string; message: string; duration: number }
interface PluginOptions { position?: ToastPosition }
type ModalType = 'danger' | 'info' | 'warning' | 'success'
```

`ModalOptions` is the table above.

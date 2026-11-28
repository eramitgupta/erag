---
title: "CSS Variables and Styling Guide"
description: "Restyle toasts and confirm modals by targeting erag- prefixed classes and the --toast-bg variable, with selectors strong enough to beat scoped CSS."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/vue-toastification/docs/styling.md
</div>

# CSS and Styling

Learn how `@erag/vue-toastification` scopes styles and how to customize component layouts. Use this page when the default colors, sizes or fonts don't match your design, or when you want a dark look for the modal. Make sure the stylesheet is imported first, as shown in [Setup](./setup.html).

## Scoped CSS Prefixes

To prevent style leaks and collisions with popular CSS frameworks (such as Tailwind CSS, Bootstrap, or custom styling rules), all package selectors are scoped using the **`erag-`** prefix.

The components also use Vue's scoped styles. When the package is built, each rule gets a `data-v-…` attribute selector added, for example `.erag-toast.erag-success[data-v-…]`. That raises their specificity, so a plain `.erag-toast { … }` in your stylesheet usually loses. Start your selectors with the container ids the plugin creates, `#erag-toast-container` and `#erag-modal-container`. An id beats any number of classes.

## Key CSS selectors

You can target the following class selectors in your global stylesheets to apply custom design themes:

| Selector | Description |
| :--- | :--- |
| `.erag-toast-container` | Main wrapper housing the active lists of toasts. Also gets `.erag-top-left`, `.erag-bottom-right` and so on. |
| `.erag-toast` | Outer box of a single toast alert, 320px wide. |
| `.erag-toast.erag-success` | Success variant (green, `#27ae60`). |
| `.erag-toast.erag-error` | Error variant (red, `#c0392b`). |
| `.erag-toast.erag-warning` | Warning variant (orange, `#d35400`). |
| `.erag-toast.erag-info` | Info variant (blue, `#2980b9`). |
| `.erag-toast-icon`, `.erag-toast-content`, `.erag-toast-close` | Icon, text block and × button inside a toast. |
| `.erag-modal-backdrop` | Fullscreen background overlay of the confirmation modal. |
| `.erag-modal-container` | The white dialog box. |
| `.erag-modal-title`, `.erag-modal-message` | Heading and body text of the dialog. |
| `.erag-btn-info`, `.erag-btn-success`, `.erag-btn-warning`, `.erag-btn-danger` | Confirm button, one class per modal type. |
| `.erag-btn-cancel` | Cancel button. |

## CSS variables

Each toast sets its own variables, which you can override:

| Variable | Used for | Default |
| -------- | -------- | ------- |
| `--toast-bg` | Toast background | The type color above |
| `--toast-color` | Color of the progress layer that fills the toast | `#333` at 15% opacity |
| `--duration` | Length of the progress animation | Set inline from the toast's duration |

Toast text and icons are white, set with `color: white`.

## Customizing styles

To customize toasts and modal overlays, declare overrides under the container ids:

```css
/* Brand colors for success and error toasts */
#erag-toast-container .erag-toast.erag-success {
  --toast-bg: #15803d;
}
#erag-toast-container .erag-toast.erag-error {
  --toast-bg: #b91c1c;
}

/* Rounder, wider toasts */
#erag-toast-container .erag-toast {
  width: 360px;
  border-radius: 12px;
}

/* Modal buttons that fit your design system */
#erag-modal-container .erag-btn-danger {
  font-family: 'Outfit', sans-serif;
  border-radius: 8px;
}

/* A dark modal */
@media (prefers-color-scheme: dark) {
  #erag-modal-container .erag-modal-container {
    background: #1f2937;
    color: #f9fafb;
  }
  #erag-modal-container .erag-modal-footer {
    background: #111827;
  }
}
```

After this, success toasts are a darker green, all toasts are 360px wide with round corners, and the modal turns dark when the system uses dark mode.

## Common mistakes

- **Overrides that do nothing.** The selector is not specific enough to beat the scoped rule. Add `#erag-toast-container` or `#erag-modal-container` in front.
- **Writing `.erag-btn-confirm` or `.erag-toast-success`.** Those classes don't exist. Use the names in the table above.
- **A global `.erag-success` rule.** The same class name is used on success toasts and on the success icon in the modal. Scope your rule with a container id.
- **Changing `.erag-toast` text color.** The text color is set on `.erag-toast`, but the icon and × button set their own `color: white`. Override those too.

Related: [Package Features](./features.html) and [Toast Usage](./toast-usage.html).

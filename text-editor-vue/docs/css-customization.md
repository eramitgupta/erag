---
title: "Style the Vue 3 Editor: CSS Variables and Dark Mode"
description: "Change the look of the Vue 3 editor with CSS variables and classes: colors, dark mode, toolbar spacing, dialogs, mentions and merge tags."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/css-customization.md
</div>


# CSS customization for the Vue 3 editor

You can restyle the whole editor with plain CSS. Every class starts with `.erag-` and every variable starts with `--erag-`.

- **To change colors and sizes**, set the [CSS variables](#essential-css-variable-reference). Start here.
- **To change one element**, target its `.erag-*` class.
- **To replace the toolbar completely**, use [headless mode](./headless.html).

Put your CSS in a global stylesheet that loads after `@erag/text-editor-vue/style.css`. A `<style scoped>` block needs `:deep()` to reach inside the editor, and it cannot reach dialogs, because they are placed directly in `body`.

---

## Dark mode

The editor follows the user's system theme by default. If your app has its own theme switch, put `class="dark"` or `data-theme="dark"` on `<html>`. This works with Tailwind-style theme toggles.

```html
<html class="dark"></html>
```

To set light or dark from code:

```ts
document.documentElement.dataset.theme = isDark ? 'dark' : 'light';
```

`data-theme="light"` keeps the editor light even when the system is dark. The class or attribute must be on `<html>`, because dialogs and table menus live in `body`.

Use the same variables to change either theme:

```css
:root {
    --erag-editor-surface: #ffffff;
    --erag-editor-text-color: #1f2937;
}

html.dark {
    --erag-editor-surface: #101827;
    --erag-editor-panel: #172033;
    --erag-editor-text-color: #f8fafc;
    --erag-editor-active-color: #22c55e;
}
```

---

## Essential CSS Variable Reference

The values below are the light theme defaults. Copy only the ones you want to change.

### Colors, borders and shadows

Set these on `:root`, so dialogs and menus get them too. For dark mode, set them on `html.dark`.

```css
:root {
    --erag-editor-border-color: #d9dce1;
    --erag-editor-border-subtle: #e7eaf0;
    --erag-editor-border-light: #edf0f4;
    --erag-editor-border-muted: #e2e7ee;
    --erag-editor-border-strong: #cbd5e1;
    --erag-editor-border-input: #cfd6df;
    --erag-editor-border-control: #d8dee8;
    --erag-editor-text-color: #1f2937;
    --erag-editor-text-strong: #273142;
    --erag-editor-text-secondary: #334155;
    --erag-editor-text-muted: #64748b;
    --erag-editor-text-subtle: #9ca3af;
    --erag-editor-muted-color: var(--erag-editor-text-muted);
    --erag-editor-surface: #ffffff;
    --erag-editor-panel: #f8fafc;
    --erag-editor-surface-muted: #f1f5f9;
    --erag-editor-hover-bg: #f0f3f7;
    --erag-editor-active-color: #2563eb;
    --erag-editor-active-hover: #1d4ed8;
    --erag-editor-active-bg: #eaf2ff;
    --erag-editor-active-bg-hover: #eff6ff;
    --erag-editor-active-border: #bfdbfe;
    --erag-editor-focus-color: #93b4f5;
    --erag-editor-danger-color: #dc2626;
    --erag-editor-danger-hover: #b91c1c;
    --erag-editor-danger-text: #b42318;
    --erag-editor-tooltip-surface: #111827;
    --erag-editor-shadow: 0 10px 28px rgb(15 23 42 / 14%);
    --erag-editor-shadow-sm: 0 8px 24px rgb(15 23 42 / 12%);
    --erag-editor-shadow-lg: 0 22px 55px rgb(15 23 42 / 25%);
    --erag-editor-overlay: rgb(15 23 42 / 38%);
    --erag-editor-code-bg: #f1f5f9;
    --erag-editor-radius: 9px;
}
```

The height is not in this list. Set it with the [`height` option](./configuration.html#layout-and-behavior).

### Mentions, merge tags and images

Set these on `.erag-editor`. By default most of them follow the colors above, so you often do not need them.

```css
.erag-editor {
    /* Mentions (@) */
    --erag-mention-dropdown-width: 280px;
    --erag-mention-dropdown-max-height: 320px;
    --erag-mention-active-background: var(--erag-editor-active-color);
    --erag-mention-active-color: #ffffff;
    --erag-mention-border-color: var(--erag-editor-border-muted);
    --erag-mention-shadow: var(--erag-editor-shadow-sm);
    --erag-mention-chip-background: var(--erag-editor-active-bg);
    --erag-mention-chip-color: var(--erag-editor-active-hover);
    --erag-mention-hover-card-width: 240px;
    --erag-mention-hover-card-min-height: 68px;

    /* Merge tags ({{ }}) */
    --erag-merge-tag-dropdown-width: 320px;
    --erag-merge-tag-dropdown-max-width: 420px;
    --erag-merge-tag-sidebar-width: 380px;
    --erag-merge-tag-active-background: var(--erag-editor-active-color);
    --erag-merge-tag-active-color: #ffffff;
    --erag-merge-tag-chip-background: var(--erag-editor-active-bg);
    --erag-merge-tag-chip-color: var(--erag-editor-active-hover);

    /* Image resizing */
    --erag-image-resize-color: var(--erag-editor-active-color);
    --erag-image-resize-handle-size: 12px;
    --erag-image-delete-background: var(--erag-editor-danger-color);

    /* Image upload card */
    --erag-image-upload-actions-space: 46px;
    --erag-image-upload-z-index: 60;
    --erag-image-upload-color: var(--erag-editor-active-color);
    --erag-image-upload-background: var(--erag-editor-panel);
    --erag-image-upload-border: var(--erag-editor-focus-color);
    --erag-image-upload-shadow: var(--erag-editor-shadow);
}
```

---

## Style one element

1. Right-click the element in your browser and choose **Inspect**.
2. Find its `.erag-*` class, such as `.erag-mention` or `.erag-dialog`.
3. Add a rule for it in your own CSS:

```css
.erag-editor .erag-mention {
    background-color: #ccfbf1;
    color: #0f766e;
    border-radius: 6px;
}
```

Load your stylesheet after `@erag/text-editor-vue/style.css`. You should not need `!important`.

---

## Toolbar, menubar, and mention spacing

The toolbar and menubar adjust to the width of the editor. See [how they respond](./editing-experience.html#responsive-toolbar-and-menus).

| Part                              | Class                          |
| --------------------------------- | ------------------------------ |
| Toolbar button                    | `.erag-toolbar__button`        |
| Toolbar dropdown                  | `.erag-toolbar__select`        |
| Second row, opened with **More**  | `.erag-toolbar__overflow-row`  |
| Menubar button                    | `.erag-menubar__button`        |

For tighter toolbar spacing, set these on `.erag-toolbar`:

```css
.erag-editor .erag-toolbar {
    --erag-toolbar-inline-padding: clamp(4px, 0.7vw, 8px);
    --erag-toolbar-group-gap: clamp(0px, 0.18vw, 2px);
    --erag-toolbar-group-padding: clamp(2px, 0.42vw, 5px);
}
```

This makes the menus and mention list more compact:

```css
.erag-editor .erag-toolbar__overflow-row {
    padding-block: 2px;
}

.erag-editor .erag-menubar__button {
    padding: 5px 7px;
}

.erag-editor .erag-mention-dropdown__item {
    min-height: 46px;
    gap: 7px;
    padding: 5px 8px;
}

.erag-editor .erag-mention-dropdown__avatar,
.erag-editor .erag-mention-dropdown__avatar-fallback {
    width: 34px;
    height: 34px;
    flex-basis: 34px;
}
```

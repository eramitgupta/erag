---
title: "Introduction to the Vue 3 Rich Text Editor Component"
description: "See what the @erag/text-editor-vue rich text editor for Vue 3 can do, how v-model and init options work, and which guide covers each feature."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/introduction.md
</div>


# Introduction to the Vue 3 rich text editor

`@erag/text-editor-vue` is a rich text (WYSIWYG) editor component for Vue 3. You bind HTML with `v-model`, pass options with `init`, and get a menubar, toolbar and status bar without extra setup.

Vue is its only peer dependency. Its props, events, slots and methods are all typed.

## Quick example

[Install the package](/installation.html), then copy this component:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('<p>Hello</p>');
</script>

<template>
    <Editor v-model="content" />
</template>
```

`content` always holds the current HTML, ready to save.

## How v-model works

- The editor emits `update:modelValue` only when the HTML really changes.
- When you assign a new value to `content`, the editor shows it and does not emit it back, so there is no update loop.
- The editor sanitizes the HTML you pass in before showing it. Your own value stays as it is until the next edit.

## Default editor and options

Leave out `init` to get the standard editor: all the standard menus, the full toolbar and the status bar. [Mentions](/mentions.html), [merge tags](/merge-tags.html) and [templates](/templates.html) stay off until you set them up.

To change something, pass only the options you need. This is a small editor for comments:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');
const commentEditor: EditorInit = {
    height: 240,
    menubar: false,
    statusbar: false,
    toolbar: 'bold italic | bullist numlist checklist | link',
};
</script>

<template>
    <Editor v-model="content" :init="commentEditor" />
</template>
```

- Options you leave out keep their defaults.
- An array replaces the default array. It is not merged with it.
- `toolbar` shows only the buttons you list, and `menubar` only the menus you list.
- `plugins` works as a filter: leave a plugin out, and its buttons and menu items disappear.

The [configuration reference](/configuration.html) lists every option.

## Headless mode

Want your own toolbar design? Set `headless: true` in `init` to start without the built-in menubar, toolbar, status bar and frame, then add your own controls. See [headless mode](/headless.html).

## Features and guides

| What you want to do                                             | Guide                                                                                                |
| --------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| Bind HTML, change options, use readonly mode, call methods      | [Usage](/usage.html), [API reference](/api.html)                                                     |
| Choose which menus to show                                      | [Menubar customization](/menubar-customization.html)                                                 |
| Undo, paste, shortcuts, toolbar overflow, word count, print     | [Workflow and responsive UI](/editing-experience.html)                                               |
| Format headings, fonts, sizes, colors, line height and case     | [Text formatting](/text-formatting.html)                                                             |
| Add bulleted, numbered and nested lists, checklists and indents | [Lists and indentation](/lists-and-indentation.html)                                                 |
| Add links and anchors                                           | [Links and anchors](/links-and-anchors.html)                                                         |
| Embed video, audio and iframes                                  | [Media and embeds](/media-and-embeds.html)                                                           |
| Create and edit tables                                          | [Table editor](/table-editor.html)                                                                   |
| Upload, paste, align, resize and delete images                  | [Image uploads](/image-upload.html)                                                                  |
| Mention people with `@`                                         | [Mentions](/mentions.html)                                                                           |
| Insert placeholders such as a client name                       | [Merge tags](/merge-tags.html)                                                                       |
| Insert ready-made content                                       | [Templates](/templates.html)                                                                         |
| Add emoji, symbols, horizontal lines, dates and times           | [Special characters](/special-characters.html), [Date and time](/horizontal-rules-and-datetime.html) |
| Edit the HTML source, preview or go fullscreen                  | [Code, preview and fullscreen](/code-and-preview.html)                                               |
| Find and replace text                                           | [Find and replace](/find-and-replace.html)                                                           |
| Match your design, or set light and dark themes                 | [CSS customization](/css-customization.html)                                                         |
| Save content with Laravel                                       | [Laravel and Inertia](/laravel-integration.html)                                                     |
| Sanitize HTML                                                   | [Security](/security.html)                                                                           |
| Look up a type                                                  | [TypeScript types](/types.html)                                                                      |

## Good to know before you start

- **Editing engine:** the content area is a `contenteditable` element. Formatting, lists, tables and undo run on the editor's own engine, not on the browser's old `document.execCommand`.
- **Clipboard:** **Cut**, **Copy** and **Paste** in the Edit menu use the browser's Clipboard API, which can ask for permission or be blocked. Keyboard shortcuts are the reliable fallback.
- **Fullscreen:** the editor uses the browser's Fullscreen API, and falls back to CSS when that is not available.
- **Image files:** uploading a file or pasting an image needs an upload handler or URL from your app. Inserting an image by its URL works without one.
- **Server rendering:** the component can render on the server, but the content only appears after it mounts in the browser.
- **Security:** the editor sanitizes HTML in the browser only. Always sanitize it again on your server before you store or show it.

## Next steps

1. [Install the editor](/installation.html).
2. Learn the basics in [usage](/usage.html).
3. Try the [live examples](./examples.html) and copy their code.

To work on the package itself, read the [contributing guide](./contributing.html).

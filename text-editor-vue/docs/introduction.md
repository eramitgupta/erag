---
title: "Introduction to the Vue 3 Rich Text Editor"
description: "Text Editor Vue is a free rich text editor for Vue 3. See what it does, who it is for, the two ways to use it, and what your own app needs to handle."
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

Text Editor Vue is a rich text editor for Vue 3 apps. People write and format content the way they do in a word processor, and your app gets clean HTML to save.

It comes as one package, **@erag/text-editor-vue**. It is free under the MIT license, written in TypeScript, and needs nothing besides Vue.

## Who it is for

Use it wherever people write more than plain text:

- **Blogs and content sites:** articles with headings, images, tables and video.
- **Email and message tools:** ready-made templates, with merge tags for names and dates.
- **Support desks and CRMs:** replies, notes and mentions of teammates.
- **Admin panels:** product descriptions, help pages and announcements.
- **Comments and short forms:** a small editor with only a few buttons.

## What you get

- **A complete editor from the start.** The menus, toolbar and status bar are already there, and they adjust to narrow screens.
- **A small download.** The whole editor is about 73 KB, minified and gzipped.
- **Everyday writing tools.** Headings, fonts, colors, lists, checklists, links, undo, and find and replace.
- **Tables and media.** Build and edit tables, upload and resize images, and add video or audio.
- **Personal content.** Mention people, insert merge tags, and start from a template.
- **Control over the HTML.** View and edit the source, preview the result, and remove unsafe code.
- **Your own look.** Change colors, spacing and fonts with CSS variables, and switch between light and dark themes.

## Two ways to use it

**The ready-made editor** suits most projects. Add it to a page and it works. You can then hide the menus and buttons you don't need.

**Headless mode** is for teams with their own design. You build the toolbar and menus, and the editor handles the writing, formatting and undo. The [headless guide](./headless.html) shows how.

## What your app still does

The editor runs in the browser, so three jobs stay with you:

- **Saving:** the editor gives you the HTML, and your app stores it.
- **Image files:** uploads go to your own server. The [image upload guide](./image-upload.html) covers the setup.
- **Security:** the editor cleans HTML in the browser, but your server must clean it again before you store or show it. Read the [security guide](./security.html).

Using Laravel? The [Laravel and Inertia guide](./laravel-integration.html) covers all three.

## Where to go next

1. [Install the editor](./installation.html) in your Vue 3 project.
2. Learn the basics in the [usage guide](./usage.html).
3. Try the [live examples](./examples.html).

To see every setting, open the [configuration options](./configuration.html).

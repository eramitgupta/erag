---
title: "Vue 3 Editor Security: HTML Sanitization and XSS"
description: "Learn which unsafe HTML the Vue 3 editor removes, why you must clean it again on the server, and how to show saved content safely with v-html."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/security.md
</div>


# Security and HTML sanitization

The editor cleans HTML in the browser before it goes into the content, the preview or the Source code dialog. That stops most unsafe markup early. It does not replace cleaning on your server.

::: warning Always clean HTML on the server too
Anyone can skip the editor and send a request straight to your server. Treat the HTML you receive as untrusted, every time.
:::

---

## What the editor removes

| Unsafe content                                                       | What happens                                               |
| -------------------------------------------------------------------- | ---------------------------------------------------------- |
| `<script>`, `<style>`, `<noscript>`, `<template>`, `<object>`, `<embed>` | Removed with everything inside.                        |
| Any other tag that is not allowed                                    | The tag is removed and its text stays.                     |
| Event attributes such as `onclick` and `onerror`                     | Removed.                                                   |
| Links that start with `javascript:`, `vbscript:` or `data:`          | The URL is removed, even when tabs or spaces hide it.      |
| `<iframe>` without `https://`                                        | Removed. Other iframes get a `sandbox` attribute.          |
| Styles such as `url()` and `expression()`                            | Removed. Only a short list of safe CSS properties is kept. |
| A mention or merge tag that has been tampered with                   | Turned into plain text.                                    |

Images may use `data:image` URLs for PNG, JPEG, GIF and WebP.

Change what is allowed with `allowedTags`, `allowedAttributes` and `relativeUrls` in the [configuration](./configuration.html#content-and-security). Keep `sanitize: true` unless your content is already trusted.

---

## Clean the HTML on your server

Use a well-maintained sanitizer for your language, such as HTML Purifier for PHP or DOMPurify with jsdom for Node.js. The [Laravel and Inertia guide](./laravel-integration.html) shows this step for Laravel.

If you use mentions or merge tags, allow these attributes, or the chips turn into plain text:

```html
<span
    class="erag-mention"
    data-erag-mention="true"
    data-erag-mention-id="1"
    data-erag-mention-label="Amit Gupta"
    data-erag-mention-value="amit"
    contenteditable="false"
>@Amit Gupta</span>

<span
    class="erag-merge-tag"
    data-erag-merge-tag="true"
    data-erag-merge-tag-value="{{client.name}}"
    data-erag-merge-tag-name="Client name"
    contenteditable="false"
>{{client.name}}</span>
```

`data-erag-mention-value` and `data-erag-merge-tag-name` are optional, so they are not always there.

Check uploaded images on the server as well: the file type, the size and the real content. See [image upload](./image-upload.html).

---

## Rendering saved HTML with `v-html`

When you show saved content outside the editor, clean it with `sanitizeHtml` first. This uses the same rules as the editor:

```vue
<script setup lang="ts">
import { computed } from 'vue';
import { defaultEditorConfig, sanitizeHtml } from '@erag/text-editor-vue';

const props = defineProps<{ html: string }>();

const safeHtml = computed(() =>
    sanitizeHtml(props.html, {
        allowedTags: defaultEditorConfig.allowedTags,
        allowedAttributes: defaultEditorConfig.allowedAttributes,
        allowRelativeUrls: defaultEditorConfig.relativeUrls,
    }),
);
</script>

<template>
    <div v-html="safeHtml" />
</template>
```

`sanitizeHtml` works in the browser only. During server-side rendering it returns an empty string, so the content appears once the page loads in the browser.

---

## Add a Content Security Policy (CSP)

A CSP header is a second safety net: even if unsafe HTML gets through, the browser refuses to run it. This is a good starting point:

```http
Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:;
```

The editor needs `'unsafe-inline'` for styles, because text colors, fonts and alignment are saved as inline styles. If you embed videos, add their sites to `frame-src`, for example `frame-src https://www.youtube.com`.

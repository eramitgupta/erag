---
title: "Security and Sanitization in React"
description: "What the React Editor sanitizer strips from value, defaultValue, and setHtml input, why servers must sanitize again, and which attributes to allow."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/security.md
</div>


# Security and HTML Sanitization in React

Every HTML string the React `Editor` loads through `value`, `defaultValue`, or the ref method `setHtml()` passes through a built-in allowlist sanitizer while `init.sanitize` is on, which is the default. The sanitizer uses `DOMParser` and `TreeWalker` to drop common unsafe markup before content is inserted or previewed. It is not a complete XSS boundary: the HTML your app receives from `onChange` must still be sanitized on the server.

---

## Built-in Sanitization Mechanics

The internal sanitizer inspects HTML strings before inserting, previewing, or exporting content:

- ❌ **Script Stripping**: Removes `<script>`, `<style>`, `<noscript>`, `<template>`, `<object>`, and `<embed>` elements together with their content, plus inline `javascript:` URIs, data-URIs with executable content, and inline event handlers (such as `onload=`, `onerror=`, `onclick=`).
- ❌ **Unsafe Images**: Removes `<img>` elements left without a safe `src`.
- ❌ **Unsafe Iframe and Style Blocking**: Blocks unauthorized iframe protocols and dangerous style declarations (e.g. `expression()`, `behavior`, `url()` injections).
- 🔒 **Mention Markup Normalization**: Validates inserted [`@` mentions](./mentions.html) and strips unexpected or tampered attributes, keeping only allowlisted `data-erag-mention-*` properties and `contenteditable="false"`.
- 🔒 **Merge-Tag Normalization**: Preserves only valid [`.erag-merge-tag`](./merge-tags.html) tokens with the expected marker, value, and non-editable state; malformed candidates become plain text.
- 🧹 **Allowlisted Formatting**: Keeps configured tags and attributes while filtering style declarations to the package's safe property set. A `style` attribute with no safe declarations left is removed.
- 🔁 **Legacy Font Tags**: Converts `<font face="…">` and `<font color="…">` into `<span style="font-family: …; color: …">` before the allowed-tags check, so older content keeps its font and color.

---

## Defense-in-Depth and Server-Side Sanitization

::: warning IMPORTANT
Client-side sanitization is defense-in-depth and cannot replace server-side validation.
:::

Because callers can bypass browser code and submit HTTP requests directly, **always sanitize untrusted HTML on the server** with a maintained, context-appropriate sanitizer. The [Laravel and Inertia guide](./laravel-integration.html) shows where this fits in a Laravel request.

### Server-Side Allowlist Recommendation

When configuring your server sanitizer, ensure the following attributes are allowlisted for mentions and merge tags:

- **Mention Tags**: `<span class="erag-mention" data-erag-mention="true" data-erag-mention-id="..." data-erag-mention-label="..." data-erag-mention-value="..." contenteditable="false">`
- **Merge Tag Tokens**: `<span class="erag-merge-tag" data-erag-merge-tag="true" data-erag-merge-tag-value="..." data-erag-merge-tag-name="..." contenteditable="false">` (`data-erag-merge-tag-name` is optional)

---

## Showing saved HTML outside the editor

To display stored content in a React page with the same allowlist the editor uses, run it through the exported `sanitizeHtml` utility before passing it to `dangerouslySetInnerHTML`:

```tsx
import { useMemo } from 'react';
import { defaultEditorConfig, sanitizeHtml } from '@erag/text-editor-react';

export function PostBody({ html }: { html: string }) {
    const safeHtml = useMemo(
        () =>
            sanitizeHtml(html, {
                allowedTags: defaultEditorConfig.allowedTags,
                allowedAttributes: defaultEditorConfig.allowedAttributes,
                allowRelativeUrls: defaultEditorConfig.relativeUrls,
            }),
        [html],
    );

    return <div dangerouslySetInnerHTML={{ __html: safeHtml }} />;
}
```

`sanitizeHtml` returns an empty string when browser DOM APIs are unavailable, so in server-rendered pages (Next.js or Inertia SSR) sanitize the HTML on the server as well instead of relying on this call. Iframe and media rules are covered in [media and embeds](./media-and-embeds.html).

---

## Content Security Policy (CSP)

For maximum protection against XSS vulnerabilities, enforce a strict Content Security Policy (CSP) header in your web application:

```http
Content-Security-Policy: default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:;
```

---
title: "Vue 3 Rich Text Editor Configuration Options"
description: "Every init option of the Vue 3 editor with its type and default: size, toolbar, menubar, headless mode, fonts, plugins, image uploads and security."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/configuration.md
</div>


# Vue 3 editor configuration options

Pass an object to the `:init` prop to change how the editor looks and behaves. Every option is optional, and anything you leave out keeps its default.

- **It is reactive.** Use a plain object, a `ref`, a `reactive` object or a `computed`. The editor updates when it changes.
- **Arrays replace the default.** They are not merged.
- **Your object is never changed** by the editor.

```vue
<script setup lang="ts">
import { computed, shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const compact = shallowRef(false);
const content = shallowRef('');
const init = computed<EditorInit>(() => ({
    height: compact.value ? 280 : 420,
    menubar: !compact.value,
    toolbar: compact.value ? 'bold italic | link' : true,
}));
</script>

<template>
    <Editor v-model="content" :init="init" />
</template>
```

## Layout and behavior

| Option               | Type                                        | Default                  | Description                                                                                     |
| -------------------- | ------------------------------------------- | ------------------------ | ----------------------------------------------------------------------------------------------- |
| `headless`           | `boolean`                                   | `false`                  | Starts without the built-in interface so you can build your own. See [headless mode](./headless.html). |
| `height`             | `number \| string`                          | `420`                    | Initial editor height. Numbers are pixels. Use `'auto'` to grow with the content.               |
| `minHeight`          | `number \| string`                          | `240`                    | Minimum resize height.                                                                          |
| `maxHeight`          | `number \| string`                          | —                        | Optional maximum resize height.                                                                 |
| `width`              | `number \| string`                          | —                        | Optional editor width.                                                                          |
| `placeholder`        | `string`                                    | `'Write something...'`   | Empty-editor hint.                                                                              |
| `menubar`            | `boolean \| EditorMenuName[]`               | `true`                   | `true` for all menus, `false` for none, or a list of the menus to show.                         |
| `toolbar`            | `boolean \| string \| EditorToolbarGroup[]` | `true`                   | `true`, `false`, a string such as `'bold italic \| link'`, or an array of groups.               |
| `statusbar`          | `boolean`                                   | `true`                   | Shows the element path, word count, help text and resize handle.                                |
| `branding`           | `boolean`                                   | `false`                  | Reserved. It has no effect yet.                                                                 |
| `promotion`          | `boolean`                                   | `false`                  | Reserved. It has no effect yet.                                                                 |
| `resize`             | `boolean`                                   | `true`                   | Lets the user drag the editor taller or shorter from the status bar.                            |
| `readonly`           | `boolean`                                   | `false`                  | Makes the editor read-only. The `readonly` prop does the same.                                  |
| `sourceCodeEditable` | `boolean`                                   | `true`                   | Lets the user edit HTML in the Source code dialog. `false` makes it view only.                  |
| `autofocus`          | `boolean`                                   | `false`                  | Focuses the editor when the page loads.                                                         |
| `spellcheck`         | `boolean`                                   | `true`                   | Turns the browser spellcheck on or off.                                                         |
| `direction`          | `'ltr' \| 'rtl'`                            | `'ltr'`                  | Text direction.                                                                                 |
| `contentStyle`       | `string`                                    | `''`                     | Inline CSS for the text area, such as `'min-height: 10rem'`.                                    |
| `contentClass`       | `string`                                    | `''`                     | Extra class names for the text area.                                                            |
| `helpShortcutText`   | `string`                                    | `'Press Alt+0 for help'` | Status-bar help text.                                                                           |

## Formatting choices

| Option              | Type                     | Default                                  | Description                                       |
| ------------------- | ------------------------ | ---------------------------------------- | ------------------------------------------------- |
| `fontFamilyFormats` | `FontFamilyOption[]`     | 13 common families                       | `{ label, value }` options for the font selector. |
| `fontSizeFormats`   | `FontSizeOption[]`       | `8pt` through `36pt`                     | `{ label, value }` options for font size.         |
| `lineHeightFormats` | `LineHeightOption[]`     | `1` through `2`                          | `{ label, value }` options for line height.       |
| `blockFormats`      | `BlockFormatOption[]`    | paragraph, headings 1–6, pre, blockquote | Available block selector entries.                 |
| `textColors`        | `string[]`               | package color palette                    | Text-color choices.                               |
| `backgroundColors`  | `string[]`               | package color palette                    | Highlight-color choices.                          |
| `dateFormats`       | `DateTimeFormatOption[]` | ISO, numeric, long                       | Date choices. The date is made when it is inserted. |
| `timeFormats`       | `DateTimeFormatOption[]` | 24-hour, 12-hour                         | Time choices. The time is made when it is inserted. |

```ts
const init: EditorInit = {
    fontFamilyFormats: [
        { label: 'Arial', value: 'Arial' },
        { label: 'Georgia', value: 'Georgia' },
    ],
    lineHeightFormats: [
        { label: 'Compact', value: '1.2' },
        { label: 'Comfortable', value: '1.6' },
    ],
    dateFormats: [
        {
            label: 'Long date',
            type: 'date',
            options: { year: 'numeric', month: 'long', day: 'numeric' },
        },
    ],
};
```

Date and time formats show up under **Insert → Date/time**. See [horizontal rules and date-time](./horizontal-rules-and-datetime.html).

## Plugins

All plugins are on by default. Pass your own array to keep only the features you need. The buttons and menu items of the others disappear.

```ts
const init: EditorInit = {
    plugins: ['history', 'formatting', 'lists', 'link'],
    menubar: ['edit', 'format'],
    toolbar: 'undo redo | bold italic | bullist numlist | link',
};
```

Good to know:

- A toolbar button needs its plugin too. Adding `link` to `toolbar` does nothing if `'link'` is missing from `plugins`.
- History, basic formatting, bullet lists and numbered lists do not depend on `plugins`. Choose them with `toolbar` and `menubar`. Checklists need `'lists'`.
- All names are listed under [`EditorPluginName`](./types.html#editorpluginname).

## Images and uploads

| Option                    | Type                                               | Default                    | Description                                                                     |
| ------------------------- | -------------------------------------------------- | -------------------------- | ------------------------------------------------------------------------------- |
| `acceptedFormats`         | `string[]`                                         | JPEG, PNG, WebP, GIF       | Allowed image MIME types.                                                       |
| `maxImageSize`            | `number`                                           | `5 * 1024 * 1024`          | Maximum bytes per image.                                                        |
| `uploadFieldName`         | `string`                                           | `'file'`                   | Multipart field used by the URL uploader.                                       |
| `uploadHeaders`           | `Record<string, string>`                           | `{}`                       | Headers used by the URL uploader. Do not set multipart `Content-Type` manually. |
| `uploadCredentials`       | `RequestCredentials`                               | `'same-origin'`            | Fetch credential mode.                                                          |
| `imagesUploadUrl`         | `string`                                           | —                          | Endpoint for the built-in Fetch uploader.                                       |
| `imagesUploadHandler`     | `ImagesUploadHandler`                              | —                          | Consumer-controlled custom uploader.                                            |
| `imagesDeleteHandler`     | `ImagesDeleteHandler`                              | —                          | Optional server cleanup callback before editor removal.                         |
| `resolveUploadedImageUrl` | `(response: unknown) => string \| Promise<string>` | built-in common URL lookup | Resolves the URL uploader response. Use it for your response shape.             |
| `automaticUploads`        | `boolean`                                          | `true`                     | Uploads pasted images. Files picked in the image card always upload.            |
| `pasteImages`             | `boolean`                                          | `true`                     | Accepts image files from the clipboard.                                         |
| `imageFilePicker`         | `boolean`                                          | `true`                     | Shows file selection in the inline image card.                                  |
| `imageUrlInput`           | `boolean`                                          | `true`                     | Shows URL insertion in the inline image card.                                   |
| `imageResize`             | `boolean`                                          | `true`                     | Enables four-corner image resizing.                                             |
| `imageDefaultWidth`       | `number`                                           | `320`                      | Width in pixels of a newly inserted image. The user can resize it.              |

See [image uploads and resizing](./image-upload.html) for complete examples.

## Content and security

| Option              | Type                       | Default           | Description                                                                      |
| ------------------- | -------------------------- | ----------------- | -------------------------------------------------------------------------------- |
| `sanitize`          | `boolean`                  | `true`            | Applies the internal browser allowlist sanitizer.                                |
| `allowedTags`       | `string[]`                 | package allowlist | HTML elements preserved by the sanitizer.                                        |
| `allowedAttributes` | `Record<string, string[]>` | package allowlist | Attributes preserved per tag; `'*'` applies to all allowed tags.                 |
| `relativeUrls`      | `boolean`                  | `true`            | Allows safe relative link and media URLs.                                        |
| `removeScriptHost`  | `boolean`                  | `false`           | Reserved. It has no effect yet.                                                  |
| `convertUrls`       | `boolean`                  | `true`            | Reserved. It has no effect yet.                                                  |

The browser sanitizer does not replace one on your server. See [security and sanitization](./security.html).

## Tables and optional features

| Option          | Type                               | Default | Description                                                                |
| --------------- | ---------------------------------- | ------- | -------------------------------------------------------------------------- |
| `tableGridSize` | `number`                           | `10`    | Maximum rows and columns shown by the table grid picker.                   |
| `mentions`      | `boolean \| MentionConfig`         | `false` | Enables the fixed `@` autocomplete.                                        |
| `mergeTags`     | `boolean \| MergeTagConfig`        | `false` | Enables the fixed <code>&#123;&#123;</code> autocomplete and dynamic menu. |
| `templates`     | `boolean \| EditorTemplatesConfig` | `false` | Enables the configured template picker.                                    |

Read more about [tables](./table-editor.html), [mentions](./mentions.html), [merge tags](./merge-tags.html) and [templates](./templates.html).

## Snake case aliases

Use the camelCase names. These snake_case names also work, which helps when you move over from TinyMCE:

| Alias                   | Preferred option      |
| ----------------------- | --------------------- |
| `content_style`         | `contentStyle`        |
| `font_family_formats`   | `fontFamilyFormats`   |
| `font_size_formats`     | `fontSizeFormats`     |
| `line_height_formats`   | `lineHeightFormats`   |
| `images_upload_url`     | `imagesUploadUrl`     |
| `images_upload_handler` | `imagesUploadHandler` |
| `images_delete_handler` | `imagesDeleteHandler` |
| `automatic_uploads`     | `automaticUploads`    |
| `relative_urls`         | `relativeUrls`        |
| `remove_script_host`    | `removeScriptHost`    |
| `convert_urls`          | `convertUrls`         |

If you pass both, the camelCase value wins.

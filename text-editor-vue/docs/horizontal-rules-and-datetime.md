---
title: "Insert Dividers, Dates and Times in the Vue 3 Editor"
description: "Insert horizontal line dividers and the current date or time in the Vue 3 rich text editor, and set your own formats with dateFormats and timeFormats."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/horizontal-rules-and-datetime.md
</div>


# Insert horizontal lines, dates and times in the Vue 3 editor

Add a divider between sections, or drop in today's date or the current time. Both are on by default.

| To insert      | Use                                                      | Plugin name       |
| -------------- | -------------------------------------------------------- | ----------------- |
| A divider line | The `hr` toolbar button, or **Insert → Horizontal line** | `horizontal-rule` |
| A date or time | **Insert → Date/time**                                   | `date-time`       |

## Quick start

If you set your own `plugins`, `menubar`, or `toolbar`, include the names you need:

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');

const editorConfig: EditorInit = {
    plugins: ['horizontal-rule', 'date-time'],
    menubar: ['insert'],
    toolbar: 'undo redo | blocks | bold italic | hr removeformat',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

`hr` is a toolbar name. `date-time` is not: it works only from the **Insert** menu.

## Horizontal line

The editor inserts an `<hr>` at the caret, followed by an empty paragraph so you can keep typing below it:

```html
<hr />
<p><br /></p>
```

If the caret is in the middle of a paragraph, the paragraph is split around the line.

## Date and time

**Insert → Date/time** lists the current date and time in each format. Click one to insert it as plain text. It does not update later.

Dates and times use the visitor's browser language and time zone.

### Default formats

| Dates                                      | Times                     |
| ------------------------------------------ | ------------------------- |
| ISO date, such as `2026-01-31`             | 24-hour time with seconds |
| Numeric date in the visitor's local format | 12-hour time with seconds |
| Long date with the month name              |                           |

### Set your own date and time formats

Use `dateFormats` and `timeFormats`. Each list you set replaces the default list.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    dateFormats: [
        { label: 'ISO date', type: 'date', format: 'iso-date' },
        {
            label: 'Long date',
            type: 'date',
            options: { year: 'numeric', month: 'long', day: 'numeric' },
        },
    ],
    timeFormats: [
        {
            label: '24-hour time',
            type: 'time',
            options: { hour: '2-digit', minute: '2-digit', hour12: false },
        },
    ],
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

| Field     | Type                         | Required | What it does                                                       |
| --------- | ---------------------------- | -------- | ------------------------------------------------------------------ |
| `label`   | `string`                     | Yes      | A name for you. The menu shows the formatted date or time instead. |
| `type`    | `'date' \| 'time'`           | Yes      | Whether the entry is a date or a time.                             |
| `options` | `Intl.DateTimeFormatOptions` | No       | How to format it. Any `Intl.DateTimeFormat` option works.          |
| `format`  | `'iso-date'`                 | No       | Always writes `YYYY-MM-DD` and ignores `options`.                  |

- To always use one time zone, add `timeZone: 'UTC'` (or another zone) to `options`.
- To offer only times, set `dateFormats: []`. To offer only dates, set `timeFormats: []`.

The [configuration reference](./configuration.html#formatting-choices) lists the other format options.

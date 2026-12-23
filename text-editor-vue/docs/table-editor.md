---
title: "Vue 3 Editor Tables: Insert, Merge, Split and Resize"
description: "Insert tables in the Vue 3 editor from a grid, add and delete rows and columns, merge and split cells, set a header row, and style tables and cells."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/table-editor.md
</div>


# Tables in the Vue 3 editor

Users can insert a table, add rows and columns, merge and split cells, and set borders, colors and alignment. Tables are on by default. The toolbar keyword is `table`.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import { Editor, type EditorInit } from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    menubar: ['insert', 'table'],
    toolbar: 'undo redo | bold italic | table',
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

If you pass your own `plugins` list, include `'table'`, or the toolbar button and the insert items disappear.

## Insert a table

Click the toolbar button, **Insert → Table** or **Table → Insert table**, then click a size in the grid. The grid offers up to 10 × 10 cells. Change that with `tableGridSize`:

```ts
import type { EditorInit } from '@erag/text-editor-vue';

const editorConfig: EditorInit = {
    tableGridSize: 6, // up to 6 × 6
};
```

There is no field to type a size. For a bigger table, add rows and columns afterwards.

## Add and delete rows and columns

Put the caret in a cell, then use the **Table** menu, or right-click the cell for the same actions:

| Submenu    | Actions                                                  |
| ---------- | -------------------------------------------------------- |
| **Row**    | Insert row before, Insert row after, Delete row          |
| **Column** | Insert column before, Insert column after, Delete column |
| **Cell**   | Cell properties, Merge cells, Split cell                 |

**Table properties** and **Delete table** are in the main **Table** menu. All of these are disabled until the caret is in a table.

`Tab` moves to the next cell and `Shift+Tab` to the previous one. `Tab` in the last cell does not add a row.

## Merge and split cells

**To merge**, drag across the cells, or click one and `Shift`+click another. Then right-click and choose **Merge selected cells**, or use **Table → Cell → Merge cells**.

- The selection is always a rectangle. It grows to take in any merged cell it touches.
- The text of all the cells is kept in the merged cell.
- With only one cell selected, **Merge cells** joins it with the next cell in the row.

**To split**, put the caret in a merged cell and choose **Split cell**. It works for cells merged across columns or rows. Each click splits off one cell, so repeat it for larger merges.

## Resize a table

Click in a table and drag one of its corner handles. To type a width instead, use **Table properties**.

## Table properties

| Field                                    | What it changes                                                   |
| ---------------------------------------- | ----------------------------------------------------------------- |
| Width                                    | Table width, `100%` by default                                    |
| Cell padding                             | Space inside every cell                                           |
| Border width, Border style, Border color | The border around the table                                       |
| Background color                         | The highlighted cells, or the whole table if none are highlighted |
| Alignment                                | Left, center or right                                             |

- Add a unit to sizes, such as `600px` or `80%`. A plain number is ignored.
- Alignment shows only when the table is narrower than the editor.

To color cells quickly, highlight them and use **Background color** in the toolbar.

## Cell properties and header rows

**Table → Cell → Cell properties** sets the cell type, scope, horizontal alignment and vertical alignment. It applies to the cell with the caret, or to the whole first row.

To make a header row:

1. Open **Cell properties** from any cell in the table.
2. Set **Apply to** to **First row**.
3. Set **Cell type** to **Header cell** and **Scope** to **Column**.
4. Click **Apply**.

The first row is saved as `<th scope="col">` cells, which also helps screen readers.

## Show tables on your page

The cell borders you see in the editor come from its stylesheet. They are not part of the saved HTML, so style tables on the page where you show the content:

```css
.article table {
    width: 100%;
    border-collapse: collapse;
}

.article th,
.article td {
    padding: 8px;
    border: 1px solid #d9dce1;
}
```

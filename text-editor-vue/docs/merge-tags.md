---
title: "Merge Tags in the Vue 3 Editor: Setup and Replacement"
description: "Add merge tags such as client name to the Vue 3 rich text editor, insert them while typing or from a side panel, and replace them with real values in PHP."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/merge-tags.md
</div>


# Merge tags for the Vue 3 editor

Merge tags are placeholders such as <code>&#123;&#123;client.name&#125;&#125;</code> that your app replaces with real values later, for example in an email, a contract, or a PDF. People add one by typing <code>&#123;&#123;</code> or by picking it from a side panel.

Merge tags also work inside [templates](./templates.html). To tag people instead, see [mentions](./mentions.html).

## Quick start

Pass a `mergeTags` object with your list. That is enough to turn the feature on.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type MergeTagItem,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');

const tags: MergeTagItem[] = [
    { value: 'client.name', name: 'Client name', group: 'Client' },
    { value: 'client.email', name: 'Client email', group: 'Client' },
    { value: 'proposal.number', name: 'Proposal number', group: 'Proposal' },
];

const editorConfig: EditorInit = {
    mergeTags: {
        items: tags,
    },
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

If your tags change at runtime, build the config with `computed<EditorInit>()`. The editor picks up the new list.

## Merge tag options

| Option    | Type             | Default                        | What it does                                                |
| --------- | ---------------- | ------------------------------ | ----------------------------------------------------------- |
| `items`   | `MergeTagItem[]` | `[]`                           | Your tags. The package has none built in.                   |
| `enabled` | `boolean`        | `true` when you pass an object | Set it to `false` to turn merge tags off but keep the list. |
| `limit`   | `number`         | `10`                           | Most suggestions shown while typing.                        |

Without the `mergeTags` option the feature is off. This differs from mentions, which always need `enabled: true`.

### Merge tag item fields

| Field   | Type     | Required | What it is for                                     |
| ------- | -------- | -------- | -------------------------------------------------- |
| `value` | `string` | Yes      | The tag itself, with or without braces.            |
| `name`  | `string` | No       | A friendly name shown in the list and side panel.  |
| `group` | `string` | No       | A heading to list the tag under, such as `Client`. |

The editor always writes tags with double braces. `client.name`, `{client.name}`, and <code>&#123;&#123;client.name&#125;&#125;</code> all become <code>&#123;&#123;client.name&#125;&#125;</code> in the text, in events, and in the saved HTML. Items with an empty `value` are skipped.

## Insert a tag while typing

Type <code>&#123;&#123;</code> and keep typing to search by tag, name, or group. Matches that start with your text come first.

| Key                     | What it does                               |
| ----------------------- | ------------------------------------------ |
| `ArrowDown` / `ArrowUp` | Move through the results, wrapping around. |
| `Home` / `End`          | Jump to the first or last result.          |
| `Enter` / `Tab`         | Insert the selected tag.                   |
| `Escape`                | Close the list without inserting.          |

The trigger is always <code>&#123;&#123;</code>. The list does not open inside a link, inline code, or a code block.

## Insert a tag from the side panel

Click **Merge tag** in the menubar to open a panel with all your tags, listed under their group headings. Click a tag to insert it at the caret. The panel stays open so you can add more; press `Escape` to close it.

The **Merge tag** menu shows when you have at least one item. If you set your own `menubar` or `plugins` list, add `'merge-tags'` to it:

```ts
const editorConfig: EditorInit = {
    menubar: ['file', 'edit', 'insert', 'merge-tags', 'format'],
    mergeTags: {
        items: tags,
    },
};
```

See [menubar customization](./menubar-customization.html) for the other menus.

## Merge tag events

| Event              | Payload           | When it fires                                               |
| ------------------ | ----------------- | ----------------------------------------------------------- |
| `merge-tag-select` | `{ item, query }` | A tag is inserted. `query` is empty for the side panel.     |
| `merge-tag-remove` | `{ item }`        | `Backspace` or `Delete` removes the chip next to the caret. |

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type MergeTagRemoveEvent,
    type MergeTagSelectEvent,
} from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    mergeTags: {
        items: [{ value: 'client.name', name: 'Client name' }],
    },
};

function handleSelect(event: MergeTagSelectEvent): void {
    console.log('Added', event.item.value);
}

function handleRemove(event: MergeTagRemoveEvent): void {
    console.log('Removed', event.item.value);
}
</script>

<template>
    <Editor
        v-model="content"
        :init="editorConfig"
        @merge-tag-select="handleSelect"
        @merge-tag-remove="handleRemove"
    />
</template>
```

`merge-tag-remove` does not fire when a tag goes away with a deleted selection, a cut, or an undo. To know which tags a document uses, read them from the saved HTML.

## Saved HTML for a merge tag

```html
<span
    class="erag-merge-tag"
    data-erag-merge-tag="true"
    data-erag-merge-tag-value="{{client.name}}"
    data-erag-merge-tag-name="Client name"
    contenteditable="false"
    >{{client.name}}</span
>
```

- `data-erag-merge-tag-name` is there only when the item has a `name`.
- The chip is one piece. `Backspace` after it or `Delete` before it removes all of it.
- Bold, color, and other formatting wrap the chip from outside. The chip itself does not change.
- The editor adds a space after a new tag. If you type a space right away, you still get only one.
- Allow these attributes in your server sanitizer. The full list is in [security and sanitization](./security.html).

## Replace merge tags with real values

Do this on your server, just before you send or print the content. A tag can appear in two forms, and you need to handle both:

1. **A chip**, picked from the list or the side panel.
2. **Plain text**, typed by hand or written inside a template.

A simple find and replace on the HTML is not enough. It also changes the chip's `data-` attribute and leaves the chip markup in your email. Turn chips into text first, then fill in the values.

This PHP function does both. It needs PHP 8.4 or newer.

```php
use Dom\HTMLDocument;

/**
 * @param array<string, string> $values Tag names without braces, such as "client.name".
 */
function fillMergeTags(string $html, array $values): string
{
    $root = HTMLDocument::createEmpty()->createElement('div');
    $root->innerHTML = $html;

    foreach (iterator_to_array($root->querySelectorAll('span[data-erag-merge-tag="true"]')) as $chip) {
        $chip->replaceWith($chip->getAttribute('data-erag-merge-tag-value') ?? '');
    }

    return preg_replace_callback(
        '/\{\{\s*([^{}]+?)\s*\}\}/u',
        fn (array $match): string => isset($values[$match[1]])
            ? htmlspecialchars($values[$match[1]], ENT_QUOTES)
            : $match[0],
        $root->innerHTML,
    );
}

$html = fillMergeTags($template->body, [
    'client.name' => $client->name,
    'proposal.number' => $proposal->number,
]);
```

- **Escape every value**, as the function does, so a client name cannot add HTML.
- **Replace only tags you know.** Unknown tags stay as they are. Never use a tag name to look up any property or run code.
- **Never render saved HTML as a Blade, Twig, or Vue template.** Those engines would run whatever is inside the braces as code.
- **Clean the result** with your HTML sanitizer before you send it.

The [Laravel guide](./laravel-integration.html) shows the same steps in a Laravel app.

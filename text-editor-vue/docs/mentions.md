---
title: "Vue 3 Editor Mentions: Add an @Mention Autocomplete"
description: "Add @mentions to the Vue 3 rich text editor with a static list or an API search, handle select and remove events, style the list, and read the saved HTML."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/mentions.md
</div>


# Add @mentions to the Vue 3 editor

Type `@`, pick a name from the list, and it lands in the text as a small chip. The names come from an array or from your API.

Use mentions for people or records you want to link to or notify. For placeholders that your server fills in later, use [merge tags](./merge-tags.html).

::: warning Mentions are off by default
Set `enabled: true` inside `mentions`. An object with only `items` does not turn them on.
:::

## Quick start

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type MentionItem,
} from '@erag/text-editor-vue';
import '@erag/text-editor-vue/style.css';

const content = shallowRef('');

const people: MentionItem[] = [
    {
        id: 1,
        label: 'Damon Cross',
        description: 'Backend Developer',
        value: 'damon@example.com',
    },
    {
        id: 2,
        label: 'Ava Mitchell',
        description: 'Product Designer',
        value: 'ava@example.com',
    },
];

const editorConfig: EditorInit = {
    mentions: {
        enabled: true,
        items: people,
    },
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

With an array, the editor does the searching. It looks in `label`, `description`, and `value`, ignores upper and lower case, and lists matches that start with the query first.

## Load mentions from an API

Pass a function as `items` when the list is long or lives in your database. It gets the text typed after `@` and an `AbortSignal`.

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type MentionItem,
} from '@erag/text-editor-vue';

interface User {
    id: number;
    name: string;
    job_title?: string;
    avatar_url?: string;
    email?: string;
}

const content = shallowRef('');

async function searchUsers(
    query: string,
    signal: AbortSignal,
): Promise<MentionItem[]> {
    const response = await fetch(
        `/api/users/search?q=${encodeURIComponent(query)}`,
        { signal, headers: { Accept: 'application/json' } },
    );

    if (!response.ok) {
        throw new Error('Mention search failed.');
    }

    const users = (await response.json()) as User[];

    return users.map((user) => ({
        id: user.id,
        label: user.name,
        description: user.job_title,
        avatar: user.avatar_url,
        value: user.email,
    }));
}

const editorConfig: EditorInit = {
    mentions: {
        enabled: true,
        items: searchUsers,
    },
};
</script>

<template>
    <Editor v-model="content" :init="editorConfig" />
</template>
```

- **Filter and sort on the server.** The editor shows your results as they come and only cuts them to `limit`.
- **Pass `signal` to `fetch`.** It cancels old requests while the user keeps typing.
- **Throw when a search fails.** The list then shows an error with a **Retry** button.
- **Repeated searches are free.** Results are remembered until `init` changes or the editor is removed.

## Mention options

| Option              | Type                        | Default | What it does                                            |
| ------------------- | --------------------------- | ------- | ------------------------------------------------------- |
| `enabled`           | `boolean`                   | `false` | Turns mentions on. You must set it to `true`.           |
| `items`             | `MentionItem[] \| Function` | —       | The list, or a function that returns it.                |
| `minimumCharacters` | `number`                    | `0`     | Characters needed after `@` before the list opens.      |
| `debounce`          | `number`                    | `200`   | Milliseconds to wait after a key press before a search. |
| `limit`             | `number`                    | `8`     | Most results shown at once.                             |

`mentions: true` also turns the feature on, but with no `items` the list is always empty.

### Mention item fields

| Field         | Type               | Required | What it is for                                             |
| ------------- | ------------------ | -------- | ---------------------------------------------------------- |
| `id`          | `string \| number` | Yes      | Your record's ID. Saved in the HTML.                       |
| `label`       | `string`           | Yes      | The name shown in the list and in the chip.                |
| `description` | `string`           | No       | Second line in the list, such as a job title.              |
| `avatar`      | `string`           | No       | Image URL. Initials are shown when it is missing or fails. |
| `value`       | `string`           | No       | Extra data to save in the HTML, such as an email address.  |

## When the mention list opens

- The trigger is always `@`. You cannot change it.
- `@` must come at the start of the text, after a space, or after an opening bracket. An email address does not open the list.
- The query can contain letters, numbers, dots, hyphens, and underscores. A space closes the list, so `@damon` works but `@damon cross` does not.
- The list never opens inside a link, inline code, or a code block, or while the editor is disabled or read-only.

### Keyboard shortcuts

| Key                     | What it does                               |
| ----------------------- | ------------------------------------------ |
| `ArrowDown` / `ArrowUp` | Move through the results, wrapping around. |
| `Home` / `End`          | Jump to the first or last result.          |
| `Enter` / `Tab`         | Insert the selected result.                |
| `Escape`                | Close the list without inserting.          |

## Mention events

| Event            | Payload           | When it fires                                               |
| ---------------- | ----------------- | ----------------------------------------------------------- |
| `mention-search` | `{ query }`       | A search starts. Remembered searches do not fire it again.  |
| `mention-select` | `{ item, query }` | A mention is inserted.                                      |
| `mention-remove` | `{ item }`        | `Backspace` or `Delete` removes the chip next to the caret. |

```vue
<script setup lang="ts">
import { shallowRef } from 'vue';
import {
    Editor,
    type EditorInit,
    type MentionRemoveEvent,
    type MentionSelectEvent,
} from '@erag/text-editor-vue';

const content = shallowRef('');

const editorConfig: EditorInit = {
    mentions: {
        enabled: true,
        items: [{ id: 1, label: 'Damon Cross' }],
    },
};

function handleSelect(event: MentionSelectEvent): void {
    console.log(`Added ${event.item.label}, searched for "${event.query}"`);
}

function handleRemove(event: MentionRemoveEvent): void {
    console.log(`Removed ${event.item.label}`);
}
</script>

<template>
    <Editor
        v-model="content"
        :init="editorConfig"
        @mention-select="handleSelect"
        @mention-remove="handleRemove"
    />
</template>
```

In `mention-remove`, `item` has only `id`, `label`, and `value`, because those are what the chip stores.

### Find out who was mentioned

Do not count events to decide who to notify. A mention can also disappear when someone deletes a selection, cuts text, or undoes. Read the IDs from the saved HTML instead:

```ts
function getMentionedIds(html: string): string[] {
    const page = new DOMParser().parseFromString(html, 'text/html');
    const chips = page.querySelectorAll('[data-erag-mention-id]');

    return [
        ...new Set(
            [...chips].map(
                (chip) => chip.getAttribute('data-erag-mention-id') ?? '',
            ),
        ),
    ];
}
```

## Customize the suggestion list

Use slots to change how each row or message looks. The keyboard and mouse still work as before.

```vue
<Editor v-model="content" :init="editorConfig">
    <template #mention-item="{ item, active }">
        <span>{{ active ? '→' : '' }} {{ item.label }}</span>
    </template>

    <template #mention-loading="{ query }">Searching for {{ query }}…</template>

    <template #mention-empty="{ query }">Nobody matches {{ query }}</template>

    <template #mention-error="{ query, retry }">
        <button type="button" @pointerdown.prevent="retry">
            Search for {{ query }} again
        </button>
    </template>
</Editor>
```

For colors and sizes, set CSS variables after the package stylesheet:

```css
.erag-editor {
    --erag-mention-dropdown-width: 320px;
    --erag-mention-active-background: #4338ca;
    --erag-mention-chip-background: #eef2ff;
    --erag-mention-chip-color: #4338ca;
}
```

To change the rows themselves, target `.erag-editor .erag-mention-dropdown__item`, `.erag-editor .erag-mention-dropdown__avatar`, and `.erag-editor .erag-mention-dropdown__description`. See [CSS customization](./css-customization.html) for the other variables.

## Hover card

Point at a mention to see a card with the avatar, name, description, and value.

The saved HTML holds only the ID, label, and value. When you open saved content, the card shows the avatar and description only for people in your `items` array or in a search made since the page loaded.

## Saved HTML for a mention

```html
<span
    class="erag-mention"
    data-erag-mention="true"
    data-erag-mention-id="1"
    data-erag-mention-label="Damon Cross"
    data-erag-mention-value="damon@example.com"
    contenteditable="false"
    >@Damon Cross</span
>
```

- `data-erag-mention-value` is left out when the item has no `value`.
- The chip is one piece. `Backspace` after it or `Delete` before it removes all of it, and undo brings it back.
- Bold, color, and other formatting wrap the chip from outside. The chip itself does not change.
- The editor adds a space after a new mention. If you type a space right away, you still get only one.
- Allow these attributes in your server sanitizer, or saved mentions turn into plain text. The full list is in [security and sanitization](./security.html).
- The package styles chips only inside the editor. Add your own `.erag-mention` styles where you display the saved HTML.

## Troubleshooting

**Nothing happens when I type `@`.** Check that `mentions.enabled` is `true`.

**The list closes while I type.** The editor closes it when `init` changes. Create the `init` object once in `<script setup>`, not inline in the template, where it is created again on every render.

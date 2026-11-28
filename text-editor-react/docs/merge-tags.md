---
title: "Merge Tags in the React Editor"
description: "Add double-brace merge tags to the React Editor with autocomplete, a grouped sidebar, onMergeTagSelect and onMergeTagRemove props, and safe replacement."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/merge-tags.md
</div>


# Merge Tags in the React Editor

Merge tags are placeholders such as `client.name` or `invoice.amount` that your server fills in later, for example in emails or generated documents. In React you enable them through the `mergeTags` key of the `init` prop, and the `Editor` reports each insertion and removal through the `onMergeTagSelect` and `onMergeTagRemove` callback props. Typing <code>&#123;&#123;</code> opens an autocomplete list at the caret, and a **Merge tag** menubar entry opens a sidebar with every tag grouped by category.

To insert ready-made blocks of text that contain these tags, combine them with [templates](./templates.html). For people rather than placeholders, use [mentions](./mentions.html).

Merge tags are disabled by default. The trigger is fixed as <code>&#123;&#123;</code>; item values are normalized to the same double-braced form before display, insertion, and event emission.

---

## Key Highlights

<div class="features-grid">
  <div class="feature-card">
    <div class="fc-icon-large"><svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m4 13 8-11 4 2 1.5 5 2.5 2v4l-4 4-2-1.5-5-1.5-4-2Z"/><path d="M12 12 4 13"/><path d="M12 12l8-4"/></svg></div>
    <h3>Fixed Trigger</h3>
    <p>In the React editor, typing <code>&#123;&#123;</code> opens a filtered list of your tags right at the caret.</p>
  </div>
  <div class="feature-card">
    <div class="fc-icon-large"><svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2" ry="2"/><line x1="15" x2="15" y1="3" y2="21"/></svg></div>
    <h3>Grouped Slide-out Drawer</h3>
    <p>A panel that slides in from the right lists tags under the group names you set, such as <code>Client</code>, <code>Proposal</code>, or <code>Billing</code>.</p>
  </div>
  <div class="feature-card">
    <div class="fc-icon-large"><svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2H2v10l9.29 9.29c.94.94 2.48.94 3.42 0l6.58-6.58c.94-.94.94-2.48 0-3.42L12 2Z"/><path d="M7 7h.01"/></svg></div>
    <h3>Atomic Token Chips</h3>
    <p>Each inserted tag is one non-editable token, so <code>Backspace</code> or <code>Delete</code> removes it whole. A non-breaking space follows the token unless a space is already there.</p>
  </div>
  <div class="feature-card">
    <div class="fc-icon-large"><svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2" ry="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg></div>
    <h3>Safe HTML Storage</h3>
    <p>The HTML passed to <code>onChange</code> stores each tag in data attributes such as <code>data-erag-merge-tag-value</code>, ready for server-side replacement.</p>
  </div>
</div>

---

## Configuration and Item Interface

Define merge tag items in `init.mergeTags`:

```ts
import type { EditorInit, MergeTagItem } from '@erag/text-editor-react';

const mergeTagItems: MergeTagItem[] = [
    { value: '{{amit}}', name: 'Consultant name' },
    { value: '{{client.name}}', name: 'Client name', group: 'Client' },
    {
        value: '{{client.salutation}}',
        name: 'Client salutation',
        group: 'Client',
    },
    {
        value: '{{submission.date}}',
        name: 'Submission date',
        group: 'Proposal',
    },
    {
        value: '{{proposal.number}}',
        name: 'Proposal number',
        group: 'Proposal',
    },
];

const editorConfig: EditorInit = {
    mergeTags: {
        enabled: true,
        limit: 10,
        items: mergeTagItems,
    },
};
```

If the items come from component state or props, build the config with `useMemo(() => ({ mergeTags: { enabled: true, items } }), [items])` (or pass an inline object — the editor detects configuration changes structurally).

| Option    | Type             | Default | Description                                      |
| --------- | ---------------- | ------- | ------------------------------------------------ |
| `enabled` | `boolean`        | `true`  | Enables the feature for an object configuration. |
| `limit`   | `number`         | `10`    | Maximum autocomplete results.                    |
| `items`   | `MergeTagItem[]` | `[]`    | Consumer-provided tags displayed by the UI.      |

The package does not invent merge tags. Supply at least one item for the menubar entry, sidebar, and suggestions to have content.

### Merge Tag Item Interface (`MergeTagItem`)

| Property | Type     | Required | Description                                                                                                                                                          |
| :------- | :------- | :------- | :------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `value`  | `string` | **Yes**  | Visible and stored token value, normally supplied as <code>&#123;&#123;client.name&#125;&#125;</code>. A bare or single-braced value is normalized to double braces. |
| `name`   | `string` | Optional | Friendly display name shown in autocomplete and the sidebar. The inserted token remains the normalized `value`.                                                      |
| `group`  | `string` | Optional | Group name used to categorize tags in the right slide-out drawer (e.g. `Client`, `Proposal`).                                                                        |

---

## Sidebar Panel and Menubar Integration

When `mergeTags.enabled` is `true`, a **Merge tag** menu option is added to the menubar. Clicking it opens a right slide-out sidebar drawer organized by category groups.

If you specify an explicit `menubar` array in configuration, include `'merge-tags'` (see [menubar customization](./menubar-customization.html) for the other menu names):

```ts
const editorConfig: EditorInit = {
    menubar: ['file', 'edit', 'insert', 'format', 'merge-tags'],
    mergeTags: {
        enabled: true,
        items: mergeTagItems,
    },
};
```

The sidebar keeps ungrouped items in a common list and renders named groups as separate sections. Clicking an item restores the saved editor selection and inserts the tag at that caret position.

## Autocomplete controls

After typing <code>&#123;&#123;</code>, suggestions are filtered against friendly names, normalized values, and group names. Starts-with matches appear before contains matches, and `limit` controls the maximum visible results.

- `ArrowDown` / `ArrowUp` moves through results and wraps.
- `Home` / `End` jumps to the first or last result.
- `Enter` / `Tab` inserts the active result.
- `Escape` closes the dropdown.
- Backspace after a token or Delete before it removes the complete token and calls `onMergeTagRemove`.

---

## Merge Tag Events

Listen to tag selection and removal with the `onMergeTagSelect` and `onMergeTagRemove` callback props:

```tsx
import { useState } from 'react';
import {
    Editor,
    type MergeTagRemoveEvent,
    type MergeTagSelectEvent,
} from '@erag/text-editor-react';

export default function App() {
    const [content, setContent] = useState('');

    function handleTagSelect(event: MergeTagSelectEvent) {
        console.log('Inserted merge tag:', event.item.value);
    }

    function handleTagRemove(event: MergeTagRemoveEvent) {
        console.log('Removed merge tag:', event.item.value);
    }

    return (
        <Editor
            value={content}
            onChange={setContent}
            init={editorConfig}
            onMergeTagSelect={handleTagSelect}
            onMergeTagRemove={handleTagRemove}
        />
    );
}
```

- **`onMergeTagSelect`**: Called with `{ item, query }` when a tag is inserted from autocomplete or the sidebar (`query` is an empty string for sidebar insertions).
- **`onMergeTagRemove`**: Called with `{ item }` when `Backspace` or `Delete` removes an inserted token.

---

## HTML Output and Backend Replacement

Inserted merge tags render as atomic non-editable token chips in exported HTML:

```html
<span
    class="erag-merge-tag"
    data-erag-merge-tag="true"
    data-erag-merge-tag-value="{{client.name}}"
    contenteditable="false"
    >&#123;&#123;client.name&#125;&#125;</span
>
```

### Backend Placeholder Resolution Example (Laravel / PHP)

Before sending an email or rendering a PDF report, parse the stored HTML and replace only recognized merge-tag elements. Avoid a global string replacement because it also changes the token's data attribute and leaves stale chip markup behind.

```php
$document = new DOMDocument();
$document->loadHTML(
    '<meta charset="utf-8"><body>'.$template->body.'</body>',
    LIBXML_HTML_NOIMPLIED | LIBXML_HTML_NODEFDTD,
);

$replacements = [
    '{{client.name}}' => $client->name,
    '{{client.salutation}}' => $client->salutation,
    '{{consultant.name}}' => $consultant->name,
];

$xpath = new DOMXPath($document);

foreach ($xpath->query('//span[@data-erag-merge-tag="true"]') as $node) {
    $token = $node->attributes?->getNamedItem('data-erag-merge-tag-value')?->nodeValue;

    if ($token !== null && array_key_exists($token, $replacements)) {
        $node->parentNode?->replaceChild(
            $document->createTextNode($replacements[$token]),
            $node,
        );
    }
}
```

Serialize the body children after replacement and pass the result through your server-side HTML sanitizer (the [security guide](./security.html) lists the attributes to allow). The [Laravel and Inertia guide](./laravel-integration.html) shows a full request flow from the React page to a Laravel controller. Only replace values from an application allowlist. Do not treat a stored tag as executable code or as an arbitrary object path.

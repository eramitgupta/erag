---
title: "Video, Audio and Embeds in React"
description: "Enable the media plugin in the React Editor to insert HTML5 video with poster and size options, audio, and sandboxed HTTPS iframe embeds from a URL."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/media-and-embeds.md
</div>


# Video, Audio and Embeds in the React Editor

Add `media` to the `plugins` and `toolbar` values of the React `Editor` `init` prop to let users insert HTML5 video, audio, or a sandboxed HTTPS iframe from a URL. The dialog takes URLs only, never raw embed code or scripts, so what reaches `onChange` is plain `<video>`, `<audio>`, or `<iframe>` markup.

Images have [their own upload flow](./image-upload.html), and ordinary hyperlinks are covered in [links and anchors](./links-and-anchors.html).

## Configuration

```tsx
import { useState } from 'react';
import { Editor, type EditorInit } from '@erag/text-editor-react';

const editorConfig: EditorInit = {
    plugins: ['media'],
    menubar: ['insert'],
    toolbar: 'media',
};

export default function LessonEditor() {
    const [content, setContent] = useState('');

    return <Editor value={content} onChange={setContent} init={editorConfig} />;
}
```

If you provide an explicit plugin array, include `media` or its toolbar and Insert-menu controls are filtered out.

## Insert media

Open **Insert → Media** or click the toolbar media button, then choose a type:

- **Video** inserts `<video controls>` and accepts width, height, and an optional safe poster URL.
- **Audio** inserts `<audio controls>` from a direct source URL.
- **Secure embed** inserts an `<iframe>` only for an `https://` source, with a restrictive sandbox and an accessible title. The blog post on [adding YouTube embeds to the editor](https://erag.in/blog/rich-text-editor-embed-youtube.html) covers getting the embed URL and allowing only trusted hosts in Laravel.

```html
<video src="/media/demo.mp4" width="640" height="360" controls></video>

<audio src="/media/demo.mp3" controls></audio>

<iframe
    src="https://www.youtube.com/embed/example"
    width="640"
    height="360"
    sandbox="allow-same-origin allow-presentation"
    title="Embedded media"
></iframe>
```

The media dialog accepts URLs, not pasted HTML. Unsafe protocols and non-HTTPS iframe sources are rejected; the [security guide](./security.html) lists what the sanitizer removes. `relativeUrls: false` can be used when your application requires absolute media URLs.

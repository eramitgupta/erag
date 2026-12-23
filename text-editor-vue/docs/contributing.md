---
title: "Contribute to the Vue 3 Rich Text Editor Package"
description: "Set up @erag/text-editor-vue on your computer, run the tests, check formatting and types, build the package, and open a pull request."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-vue/docs/contributing.md
</div>


# Contributing to @erag/text-editor-vue

Thanks for helping! This page takes you from a fresh clone to a pull request. If you only want to use the editor, go to [installation](./installation.html).

---

## Set up the project

You need Node.js 24 or newer.

```bash
git clone https://github.com/eramitgupta/text-editor-vue.git
cd text-editor-vue
npm install
```

---

## Commands

| Command              | What it does                                      |
| -------------------- | ------------------------------------------------- |
| `npm run dev`        | Rebuilds the package every time you save a file.  |
| `npm test`           | Runs the tests with Vitest.                       |
| `npm run typecheck`  | Checks the TypeScript types.                      |
| `npm run lint`       | Formats the code and fixes lint problems.         |
| `npm run lint:check` | Checks format and lint without changing files.    |
| `npm run build`      | Builds the package and its type files.            |

To run one test file:

```bash
npx vitest run tests/core/marks.test.ts
```

---

## Where things are

| Folder             | What is inside                                               |
| ------------------ | ------------------------------------------------------------ |
| `src/core`         | The editing engine: formatting, lists, blocks, undo history. |
| `src/commands`     | What each toolbar and menu command does.                     |
| `src/components`   | The Vue components: toolbar, menus and dialogs.              |
| `src/composables`  | Shared state and behavior.                                   |
| `src/config`       | Default options, menus and toolbar.                          |
| `src/styles`       | The CSS.                                                     |
| `src/types`        | The public TypeScript types.                                 |
| `tests`            | The tests, in the same folder layout as `src`.               |

---

## Before you open a pull request

1. Add or update a test for what you changed.
2. Run the checks:

```bash
npm test
npm run lint:check
npm run typecheck
npm run build
```

3. Keep the package free of runtime dependencies. Vue is a peer dependency, and nothing else is needed at runtime.
4. Explain in the pull request what changed and why.

Found a bug instead? [Open an issue](https://github.com/eramitgupta/text-editor-vue/issues) with the steps to reproduce it.

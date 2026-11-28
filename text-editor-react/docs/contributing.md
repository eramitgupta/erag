---
title: "Contributing to Text Editor React"
description: "Work on the @erag/text-editor-react source: clone the repository, use Node.js 24, and run the lint, typecheck and Vite build scripts before release."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/text-editor-react/docs/contributing.md
</div>


# Contributing to the React editor package

Thanks for helping improve `@erag/text-editor-react`. This page explains how to clone the repository, which npm scripts format, lint, and type-check the React source, and how the ESM build is produced. If you only want to use the editor in an app, start with [installation](./installation.html) and the [introduction](./introduction.html) instead.

Local development, builds, and publishing require Node.js 24 or newer. React and React DOM are peer dependencies, and the package intentionally has no runtime dependencies.

The editor is written in TypeScript with React function components and hooks (`.tsx`). The `src/` directory is organized into `types`, `commands`, `controllers`, `hooks`, `config`, `utils`, and `components`.

---

## Repository Setup

1. **Clone the repository**:

```bash
git clone https://github.com/the-erag/text-editor-react.git
cd text-editor-react
```

2. **Install dependencies**:

```bash
npm install
```

---

## Available Development Scripts

```bash
# Run Vite build in watch mode for development
npm run dev

# Run Prettier code formatting & ESLint fixes
npm run lint

# Check ESLint & Prettier without modifying files
npm run lint:check

# Run TypeScript typecheck without emitting output
npm run typecheck

# Build ESM bundle and TypeScript declaration files
npm run build
```

---

## Pre-publish Checklist

Before creating a release or publishing, run:

```bash
npm run prepublishOnly
```

This command automatically executes code formatting, ESLint checks, TypeScript verification, and the final production build.

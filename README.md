# ERAG Docs

**ERAG — Engineer • Research • Advance • Grow** · [github.com/the-erag](https://github.com/the-erag)

Main documentation workspace for ERAG open source packages.

## Projects

- `index.html` - root documentation landing page.
- `laravel-disposable-email/` - VitePress docs for Laravel Disposable Email.
- `laravel-inertia-toast/` - VitePress docs for Laravel Inertia Toast.
- `laravel-lang-sync-inertia/` - VitePress docs for Laravel Lang Sync Inertia.
- `phone-number-vue/` - VitePress docs for Phone Number Vue.
- `phone-number-react/` - VitePress docs for Phone Number React.
- `laravel-pwa/` - VitePress docs for Laravel PWA.
- `vue-toastification/` - VitePress docs for Vue Toastification.
- `text-editor-vue/` - VitePress docs for Text Editor Vue.
- `text-editor-react/` - VitePress docs for Text Editor React.
- `laravel-inertia-forms/` - VitePress docs for Laravel Inertia Forms.
- `laravel-orphan-files/` - VitePress docs for Laravel Orphan Files.
- `laravel-rust-disposable-email/` - VitePress docs for Laravel Disposable Email for Rust.
- `laravel-rust-pwa/` - VitePress docs for Laravel PWA for Rust.

## Local Setup

Install dependencies in the root workspace:

```bash
npm install
```

Install dependencies for each documentation package:

```bash
cd laravel-disposable-email && npm install
cd ../laravel-inertia-toast && npm install
cd ../laravel-lang-sync-inertia && npm install
cd ../phone-number-vue && npm install
cd ../phone-number-react && npm install
cd ../laravel-pwa && npm install
cd ../vue-toastification && npm install
cd ../text-editor-vue && npm install
cd ../text-editor-react && npm install
cd ../laravel-inertia-forms && npm install
cd ../laravel-orphan-files && npm install
cd ../laravel-rust-disposable-email && npm install
cd ../laravel-rust-pwa && npm install
cd ..
```

Start the complete docs environment from the root `docs` directory:

```bash
npm run dev
```

The root server prints the local URLs for the landing page and each package docs site.

## Contributing

1. Keep documentation clear, practical, and implementation-focused.
2. Prefer short examples that solve real Laravel, Inertia, Vue, or React use cases.
3. Update the relevant package docs folder when changing package-specific content.
4. Update `index.html` only for landing page, navigation, visual, or hub-level changes.
5. Check responsive layout after UI changes, especially mobile navigation and cards.
6. Run the affected docs server before submitting changes.

## Notes

- The root dev server reads `index.html` fresh on each request, so browser refresh should show landing page edits.
- Package docs are served through their own VitePress dev servers and proxied by `scripts/dev.mjs`.

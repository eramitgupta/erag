---
title: "Contributing to phone-number-vue"
description: "Report issues or send pull requests to eramitgupta/phone-number-vue: setup steps, the npm scripts in its package.json, and the contribution rules."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/contributing.md
</div>

# Contributing to @erag/phone-number-vue

The Vue composable is developed in [eramitgupta/phone-number-vue](https://github.com/eramitgupta/phone-number-vue), a repository of its own, and is MIT licensed. The composable is `src/usePhoneNumber.ts`, which builds its state from Vue's `ref`, `computed` and `unref`. The digit, length and mask helpers it calls are in `src/types/helpers.ts`, and the bundled countries and dial codes are in `src/data/phone.ts`.

If your change affects how a ref behaves, update the matching section of the [API reference](./api.html) or [basic usage](./usage.html) as well.

## Reporting issues

Open an issue in the Vue repository:

[github.com/eramitgupta/phone-number-vue/issues](https://github.com/eramitgupta/phone-number-vue/issues)

A useful report has:

- The package version (`npm list @erag/phone-number-vue`)
- Your Vue version (the peer range is `^3.0.0`)
- A minimal single-file component that reproduces the problem
- A small data sample, if you pass your own `countries` or a `Ref`
- What you expected and what happened instead

Security problems should not go in a public issue. Per the repository's `SECURITY.md`, report them privately to the maintainers with the affected version, reproduction steps and impact. Security fixes are made for the latest major version (`1.x`) only.

## Development setup

```bash
git clone https://github.com/eramitgupta/phone-number-vue.git
cd phone-number-vue
npm install
```

### Scripts in package.json

| Script | What it runs |
| ------ | ------------ |
| `npm run build` | `vite build` for the ES module, then `tsc` for the `.d.ts` files in `dist` |
| `npm run type-check` | `tsc --noEmit` |
| `npm run lint` | Prettier, formatting files in `src` in place |
| `npm run lint:check` | Prettier, reporting unformatted files without changing them |
| `npm run eslint` | ESLint on `src/**/*.{ts,tsx}` |
| `npm run release` | `release-it` for the maintainer's releases; it requires a clean working tree and publishes a GitHub release |

The repository's `CONTRIBUTING.md` lists this check sequence:

```bash
npm run lint
npm run type-check
npm run build
```

## Rules for changes

From the repository's `CONTRIBUTING.md`:

- The package stays standalone, with no Laravel or Inertia dependencies.
- Public APIs stay typed, and backward compatible where possible.
- User-facing changes come with updated README examples.
- Run the relevant verification commands before opening a pull request.

## Opening a pull request

Create a focused branch and commit with a clear message:

```bash
git checkout -b feature/your-change
git commit -m "feat: describe your change"
```

In the pull request, describe the problem, your solution, and the verification commands you ran.

## Code of Conduct

Contributors are expected to follow the [Contributor Covenant Code of Conduct](https://github.com/eramitgupta/phone-number-vue/blob/main/CODE_OF_CONDUCT.md).

## License

MIT License © [eramitgupta](https://github.com/eramitgupta). The [Phone Number Vue home page](./) has an overview of the composable, and the [introduction](./introduction.html) covers what it does in more detail.

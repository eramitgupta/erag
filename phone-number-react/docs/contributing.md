---
title: "Contributing to phone-number-react"
description: "How to report bugs and open pull requests on the eramitgupta/phone-number-react repository, plus the npm scripts that lint, type-check and build the hook."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/contributing.md
</div>

# Contributing to @erag/phone-number-react

The React hook has its own repository, [eramitgupta/phone-number-react](https://github.com/eramitgupta/phone-number-react), and is released under the MIT license. The hook is in `src/usePhoneNumber.ts`, the cleaning, length and mask helpers are in `src/types/helpers.ts`, and the bundled country and dial-code lists are in `src/data/phone.ts`.

Before changing behavior, check how it is documented in the [API reference](./api.html) and the [introduction](./introduction.html), so the docs and the code stay in step.

## Reporting issues

Open an issue on GitHub:

[github.com/eramitgupta/phone-number-react/issues](https://github.com/eramitgupta/phone-number-react/issues)

Include:

- The package version (`npm list @erag/phone-number-react`)
- Your React version (the peer range is `^18.0.0 || ^19.0.0`)
- A minimal React function component that shows the problem
- A small data sample if you pass your own `countries`
- The expected and actual output

Do not open a public issue for a security problem. The repository's `SECURITY.md` asks for a private report to the maintainers with the affected version, steps to reproduce, and the impact. Only the latest major version (`1.x`) gets security fixes.

## Development setup

```bash
git clone https://github.com/eramitgupta/phone-number-react.git
cd phone-number-react
npm install
```

`@types/react` is a dev dependency of the repository, so the hook type-checks against React types without installing anything else.

### Available scripts

These are the scripts defined in the repository's `package.json`:

| Script | What it runs |
| ------ | ------------ |
| `npm run build` | `vite build`, then `tsc` to emit declarations into `dist` |
| `npm run type-check` | `tsc --noEmit` |
| `npm run lint` | Prettier, writing fixes to files in `src` |
| `npm run lint:check` | Prettier in check mode, without writing |
| `npm run eslint` | ESLint over `src/**/*.{ts,tsx}` |
| `npm run release` | `release-it`, used by the maintainer to publish; it needs a clean working tree and creates a GitHub release |

Run them in this order before opening a pull request:

```bash
npm run lint
npm run type-check
npm run build
```

## Guidelines

The repository's `CONTRIBUTING.md` sets these rules:

- Keep the package standalone. Do not add Laravel or Inertia dependencies.
- Keep public APIs typed and backward compatible when possible.
- Add or update README examples when you change user-facing behavior.
- Run the relevant verification commands before opening a pull request.

## Submitting a pull request

Work on a focused branch and write a clear commit message:

```bash
git checkout -b feature/your-change
git commit -m "feat: describe your change"
```

Then open a pull request that describes the problem, the solution, and the commands you ran to check it.

## Code of Conduct

This project follows the [Contributor Covenant Code of Conduct](https://github.com/eramitgupta/phone-number-react/blob/main/CODE_OF_CONDUCT.md). Please be respectful in all interactions.

## License

MIT License © [eramitgupta](https://github.com/eramitgupta). For an overview of the package itself, go back to the [Phone Number React home page](./).

---
title: 'Requirements'
description: 'Versions needed to use Laravel Inertia Forms: PHP 8.3+, Laravel 13, Inertia 3, Tailwind CSS 4, and Vue 3.5+, React 19, or Svelte 5.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-inertia-forms/docs/guide/requirements.md
</div>

<div class="doc-category">Getting Started</div>

# Requirements

Check these versions before you run `composer require`. Laravel Inertia Forms is built for the current Laravel and Inertia releases only, and both the Composer package and the npm packages declare those versions, so an older app will not install it. The table below comes from the package's Composer constraints on Packagist and the peer dependencies of the npm packages.

| Dependency   | Version         |
| ------------ | --------------- |
| PHP          | 8.3 or newer    |
| Laravel      | 13.x            |
| Inertia.js   | 3.x (server and client adapter) |
| Tailwind CSS | 4.x             |

Pick **one** frontend framework:

| Framework | Version | npm package                  |
| --------- | ------- | ---------------------------- |
| Vue       | 3.5+    | `@erag/inertia-forms-vue`    |
| React     | 19      | `@erag/inertia-forms-react`  |
| Svelte    | 5       | `@erag/inertia-forms-svelte` |

The frontend packages declare the Inertia client adapter for their framework (for example `@inertiajs/react` 3.x) as a peer dependency. They use Inertia's `useForm` helper to submit.

## Exact constraints

**`erag/inertia-forms`** (Composer). Every release so far, `v0.0.1` to `v0.0.3`, requires:

| Package | Constraint |
| ------- | ---------- |
| `php` | `^8.3` |
| `illuminate/auth`, `console`, `contracts`, `database`, `http`, `routing`, `support`, `validation` | `^13.0` |
| `inertiajs/inertia-laravel` | `^3.0` |

**Frontend packages** (npm). Releases `0.0.1` and `0.0.2` declare these peer dependencies:

| Package | Peer dependencies |
| ------- | ----------------- |
| `@erag/inertia-forms-vue` | `vue` `^3.5.0`, `@inertiajs/vue3` `^3.0.0` |
| `@erag/inertia-forms-react` | `react` `^19.0.0`, `react-dom` `^19.0.0`, `@inertiajs/react` `^3.0.0` |
| `@erag/inertia-forms-svelte` | `svelte` `^5.0.0`, `@inertiajs/svelte` `^3.0.0` |

Tailwind CSS is not listed as a dependency of any package, so npm will not warn you about it. The components are styled with Tailwind 4 utility classes, and the setup uses Tailwind 4's `@source` directive. See [Installation](/guide/installation#_3-let-tailwind-scan-the-package).

## Check your app

Run these in your project to see what you have:

```bash
php -v
composer show laravel/framework inertiajs/inertia-laravel
npm ls vue @inertiajs/vue3 tailwindcss   # or react react-dom @inertiajs/react / svelte @inertiajs/svelte
```

You are ready when `php -v` reports 8.3 or higher, `laravel/framework` is 13.x, `inertiajs/inertia-laravel` is 3.x, and npm lists your framework, a 3.x Inertia adapter and Tailwind 4.x.

## What happens if a requirement is not met

- **PHP below 8.3, or Laravel 12 and below.** Composer stops and says your requirements could not be resolved. It names `php` or one of the `illuminate/*` packages as the conflict. Nothing is installed. Upgrade first; there is no older release that supports these versions.
- **`inertiajs/inertia-laravel` 1.x or 2.x.** Composer fails the same way, because the package needs `^3.0`. Upgrade Inertia on the server and the client together.
- **An older Vue, React, Svelte or Inertia client.** npm reports a peer dependency conflict (`ERESOLVE`) and stops. Forcing it with `--force` or `--legacy-peer-deps` installs the package, but it is not supported and may break at runtime.
- **Tailwind missing, Tailwind 3, or a wrong `@source` path.** The install succeeds, but the forms render without styles because Tailwind never generates the classes the components use. See [Styling](/frontend/styling).

::: warning Older versions
Laravel 12 and below, and Inertia 1.x or 2.x, are not supported. The PHP package requires `illuminate/*` `^13.0`.
:::

## Next steps

- [Installation](/guide/installation) for the Composer package, the npm package and the Tailwind line.
- [Quick Start](/guide/quick-start) to build your first form.
- [Introduction](/guide/introduction) for how the PHP class and the `<Form>` component fit together.

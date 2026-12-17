---
title: 'Requirements'
description: 'Versions Laravel Inertia Forms needs: PHP 8.3+ and Laravel 13, or Rust 1.99+ and Laravel Rust 0.4, with Inertia 3, Tailwind CSS 4, and Vue 3.5+, React 19 or Svelte 5.'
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

Check these versions before you install. Laravel Inertia Forms is built for the current Laravel and Inertia releases only. The server package and the npm packages declare those versions, so an older app will not install it.

The server side comes in two versions: the Composer package for Laravel (PHP), and the `laravel-rust-inertia-forms` crate for Laravel Rust. Pick your server in the tabs below. Every tab on the page switches with it, and the docs remember your choice. The frontend is the same for both.

## Server

<StackTabs choice="backend">
<template #php>

| Dependency   | Version                         |
| ------------ | ------------------------------- |
| PHP          | 8.3 or newer                    |
| Laravel      | 13.x                            |
| Inertia.js   | 3.x (server and client adapter) |
| Tailwind CSS | 4.x                             |

</template>
<template #rust>

| Dependency   | Version                      |
| ------------ | ---------------------------- |
| Rust         | 1.99 or newer (edition 2024) |
| Laravel Rust | `laravel-rust` 0.4.x         |
| Inertia.js   | 3.x client adapter           |
| Tailwind CSS | 4.x                          |

</template>
</StackTabs>

## Frontend

Pick **one** frontend framework:

| Framework | Version | npm package                  |
| --------- | ------- | ---------------------------- |
| Vue       | 3.5+    | `@erag/inertia-forms-vue`    |
| React     | 19      | `@erag/inertia-forms-react`  |
| Svelte    | 5       | `@erag/inertia-forms-svelte` |

The frontend packages declare the Inertia client adapter for their framework (for example `@inertiajs/react` 3.x) as a peer dependency. They use Inertia's `useForm` helper to submit.

## Exact constraints

These come from the package's Composer constraints on Packagist, its `Cargo.toml`, and the peer dependencies of the npm packages.

<StackTabs choice="backend">
<template #php>

**`erag/inertia-forms`** (Composer). Every release so far, `v0.0.1` to `v0.0.3`, requires:

| Package | Constraint |
| ------- | ---------- |
| `php` | `^8.3` |
| `illuminate/auth`, `console`, `contracts`, `database`, `http`, `routing`, `support`, `validation` | `^13.0` |
| `inertiajs/inertia-laravel` | `^3.0` |

</template>
<template #rust>

**`laravel-rust-inertia-forms`** (Cargo). Release `0.0.2` requires Rust 1.99 and:

| Crate | Version |
| ----- | ------- |
| `laravel-rust` | `0.4` |
| `serde`, `serde_json` | `1` |

</template>
</StackTabs>

**Frontend packages** (npm). Releases `0.0.1` to `0.0.3` declare these peer dependencies:

| Package | Peer dependencies |
| ------- | ----------------- |
| `@erag/inertia-forms-vue` | `vue` `^3.5.0`, `@inertiajs/vue3` `^3.0.0` |
| `@erag/inertia-forms-react` | `react` `^19.0.0`, `react-dom` `^19.0.0`, `@inertiajs/react` `^3.0.0` |
| `@erag/inertia-forms-svelte` | `svelte` `^5.0.0`, `@inertiajs/svelte` `^3.0.0` |

Tailwind CSS is not listed as a dependency of any package, so npm will not warn you about it. The components are styled with Tailwind 4 utility classes, and the setup uses Tailwind 4's `@source` directive. See [Installation](/guide/installation#_3-let-tailwind-scan-the-package).

## Check your app

Run these in your project to see what you have:

::: code-group

```bash [Laravel (PHP)]
php -v
composer show laravel/framework inertiajs/inertia-laravel
```

```bash [Laravel Rust]
rustc --version
cargo tree --invert laravel-rust --depth 0
```

:::

Then check your frontend:

::: code-group

```bash [Vue]
npm ls vue @inertiajs/vue3 tailwindcss
```

```bash [React]
npm ls react react-dom @inertiajs/react tailwindcss
```

```bash [Svelte]
npm ls svelte @inertiajs/svelte tailwindcss
```

:::

<StackTabs choice="backend">
<template #php>

You are ready when `php -v` reports 8.3 or higher, `laravel/framework` is 13.x, `inertiajs/inertia-laravel` is 3.x, and npm lists your framework, a 3.x Inertia adapter and Tailwind 4.x.

</template>
<template #rust>

You are ready when `rustc` reports 1.99 or higher, `laravel-rust` is 0.4.x, and npm lists your framework, a 3.x Inertia adapter and Tailwind 4.x.

</template>
</StackTabs>

## What happens if a requirement is not met

<StackTabs choice="backend">
<template #php>

- **PHP below 8.3, or Laravel 12 and below.** Composer stops and says your requirements could not be resolved. It names `php` or one of the `illuminate/*` packages as the conflict. Nothing is installed. Upgrade first; there is no older release that supports these versions.
- **`inertiajs/inertia-laravel` 1.x or 2.x.** Composer fails the same way, because the package needs `^3.0`. Upgrade Inertia on the server and the client together.

</template>
<template #rust>

- **Rust below 1.99.** Cargo stops and says the crate requires a newer `rustc`. Run `rustup update`.
- **`laravel-rust` 0.3 or older.** Cargo builds a second copy of `laravel-rust` for the crate, and `providers.add(InertiaFormsServiceProvider::new())` fails to compile because the provider is for the other copy. Upgrade your app to 0.4, or stay on release `0.0.1`, which requires `laravel-rust` 0.3.

</template>
</StackTabs>

With either server:

- **An older Vue, React, Svelte or Inertia client.** npm reports a peer dependency conflict (`ERESOLVE`) and stops. Forcing it with `--force` or `--legacy-peer-deps` installs the package, but it is not supported and may break at runtime.
- **Tailwind missing, Tailwind 3, or a wrong `@source` path.** The install succeeds, but the forms render without styles because Tailwind never generates the classes the components use. See [Styling](/frontend/styling).

::: warning Older versions
Laravel 12 and below, Inertia 1.x or 2.x, and `laravel-rust` 0.2 or older are not supported. The PHP package requires `illuminate/*` `^13.0`, and the crate requires `laravel-rust` `0.4` (release `0.0.1` requires `0.3`).
:::

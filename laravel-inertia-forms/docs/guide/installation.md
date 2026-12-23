---
title: 'Installation'
description: 'Install the Composer package and the Vue, React, or Svelte package, then add one @source line so Tailwind CSS 4 styles the forms.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-inertia-forms/docs/guide/installation.md
</div>


<div class="doc-category">Getting Started</div>

# Installation

Installation has three steps: the Composer package (or the Rust crate), the npm package, and one line of CSS. If you are new to the package, read the [Introduction](/guide/introduction) first.

## 1. Install the Laravel package

::: code-group

```bash [Laravel (PHP)]
composer require erag/inertia-forms
```

```bash [Laravel Rust]
cargo add laravel-rust-inertia-forms
```

:::

Then run the install command:

::: code-group

```bash [Laravel (PHP)]
php artisan erag:install-inertia-forms
```

```bash [Laravel Rust]
laravel erag:install-inertia-forms
```

:::

It publishes `config/inertia-forms.php`, then prints the next steps: the Vue, React and Svelte packages to choose from, the Tailwind `@source` line, and `make:form`. A config you already published is kept; add `--force` to replace it. In Laravel Rust, the config is a Rust function in `src/config/inertia_forms.rs`.

The service provider is registered automatically through Laravel package discovery. It adds the `erag:install-inertia-forms` and `make:form` Artisan commands and the `inertia-forms` config.

In Laravel Rust, register the service provider and load the config yourself, in `src/app.rs`. Register every form that has a [remote select](/fields/combobox) or is a [wizard](/concepts/wizard) with `form::<…>()`, so the search and step-check routes can find it.

Give each of those forms a key, such as `const KEY: &str = "onboarding";` in its `impl Form`. The token the browser sends holds only that key, so renaming or moving the struct doesn't break pages that are already open. The application doesn't boot if a registered form has no key, or if two registered forms share one:

::: code-group

```php [Laravel (PHP)]
// Nothing to do: Laravel discovers the service provider,
// and the config is loaded from config/inertia-forms.php.
```

```rust [Laravel Rust]
// src/app.rs
use erag_inertia_forms::InertiaFormsServiceProvider;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            // Add .form::<OnboardingForm>() for each wizard or remote-select form.
            providers.add(InertiaFormsServiceProvider::new());
        })
        .with_config(|config, env| {
            // src/config/mod.rs declares `pub mod inertia_forms;`.
            config.set(crate::config::inertia_forms::inertia_forms(env));
        })
}
```

:::

## 2. Install the frontend package

Install the package for your framework:

::: code-group

```bash [Vue]
npm install @erag/inertia-forms-vue
```

```bash [React]
npm install @erag/inertia-forms-react
```

```bash [Svelte]
npm install @erag/inertia-forms-svelte
```

:::

## 3. Let Tailwind scan the package

The components are styled with Tailwind CSS 4 utility classes. Tailwind only generates classes it can see, so point it at the package's built files with an `@source` directive in your main CSS file (usually `resources/css/app.css`):

::: code-group

```css [Vue]
@import 'tailwindcss';

@source "../../node_modules/@erag/inertia-forms-vue/dist";
```

```css [React]
@import 'tailwindcss';

@source "../../node_modules/@erag/inertia-forms-react/dist";
```

```css [Svelte]
@import 'tailwindcss';

@source "../../node_modules/@erag/inertia-forms-svelte/dist";
```

:::

The path is relative to the CSS file. From `resources/css/app.css`, `../../` points to the project root. Adjust it if your CSS file lives elsewhere.

::: tip Forms look unstyled?
The `@source` line is missing or the path is wrong. Fix the path and restart `npm run dev`.
:::

## AI agents (Laravel Boost)

The package ships [Laravel Boost](https://laravel.com/docs/boost) guidelines and an `inertia-forms-development` skill. If your app uses Boost, load them into your agent (Claude Code, Cursor, Codex, and others):

::: code-group

```bash [Laravel (PHP)]
php artisan boost:install
```

```bash [Laravel Rust]
# Boost is for PHP apps. The Rust crate ships no agent guidelines yet:
# point your agent at the crate's README and these docs from AGENTS.md.
```

:::

Already set up Boost? Run `php artisan boost:update --discover` to pick up the new package.

## Publishing the config

`erag:install-inertia-forms` already published it. To publish (or re-publish) it by hand:

::: code-group

```bash [Laravel (PHP)]
php artisan vendor:publish --tag=inertia-forms-config
```

```bash [Laravel Rust]
laravel erag:install-inertia-forms --force
```

:::

`make:form` needs nothing published; it uses the stub inside the package. See [Artisan Command and Config](/reference/artisan-config) for both.

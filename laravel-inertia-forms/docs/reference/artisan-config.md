---
title: 'Artisan Command and Config'
description: 'Install with php artisan erag:install-inertia-forms, generate form classes with php artisan make:form, and publish the inertia-forms config and language files.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-inertia-forms/docs/reference/artisan-config.md
</div>


<div class="doc-category">Reference</div>

# Artisan Command and Config

## `erag:install-inertia-forms`

Run it once after `composer require erag/inertia-forms` (or `cargo add laravel-rust-inertia-forms`):

::: code-group

```bash [Laravel (PHP)]
php artisan erag:install-inertia-forms
```

```bash [Laravel Rust]
laravel erag:install-inertia-forms
```

:::

It does two things:

1. Publishes the config to `config/inertia-forms.php` (see [Configuration](#configuration)). In Laravel Rust: `src/config/inertia_forms.rs`.
2. Prints the next steps: the npm package for Vue, React or Svelte, the Tailwind `@source` line, and `make:form`.

::: code-group

```text [Laravel (PHP)]
   INFO  Installing Inertia Forms.

  config/inertia-forms.php ............................. PUBLISHED
```

```text [Laravel Rust]
   INFO  Installing Inertia Forms.

  src/config/inertia_forms.rs .......................... PUBLISHED
```

:::

If the config already exists it is kept and shown as `SKIPPED`. Pass `--force` to replace it with the package's current version:

::: code-group

```bash [Laravel (PHP)]
php artisan erag:install-inertia-forms --force
```

```bash [Laravel Rust]
laravel erag:install-inertia-forms --force
```

:::

| Option | Description |
| ------ | ----------- |
| `--force` | Overwrite the config if it was already published. |

## `make:form`

Generate a new form class:

::: code-group

```bash [Laravel (PHP)]
php artisan make:form CreateUserForm
```

```bash [Laravel Rust]
laravel make:form CreateUserForm
```

:::

This creates `app/Forms/CreateUserForm.php` in the `App\Forms` namespace, straight from the stub inside the package. Nothing needs to be published first. In Laravel Rust, it creates `src/forms/create_user_form.rs` and adds `pub mod create_user_form;` to `src/forms/mod.rs`:

::: code-group

```php [Laravel (PHP)]
<?php

namespace App\Forms;

use Erag\InertiaForms\Fields\Submit;
use Erag\InertiaForms\Fields\TextInput;
use Erag\InertiaForms\Form;

class CreateUserForm extends Form
{
    /**
     * Named route the form submits to.
     */
    protected ?string $actionRoute = null;

    /**
     * @return array<int, \Erag\InertiaForms\Fields\Field|\Erag\InertiaForms\Fields\Fieldset>
     */
    public function fields(): array
    {
        return [
            TextInput::make('name')->required(),
            Submit::make('Save'),
        ];
    }
}
```

```rust [Laravel Rust]
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct CreateUserForm;

impl Form for CreateUserForm {
    // The name the form's token holds, for a wizard or a remote select. Keep it when you rename
    // or move the struct.
    const KEY: &str = "create_user_form";

    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("name").required(), Submit::make("Save")]
    }

    fn settings(&self) -> Settings {
        // The route the form submits to, such as `Settings::new().route(users::store, ())`.
        Settings::new()
    }
}
```

:::

Set `$actionRoute` to your route name and replace the fields. In Laravel Rust, set the route in `settings()`, and register the form with the service provider if it is a wizard or has a remote select (the command reminds you). The command names the form's `KEY` after its file, such as `create_user_form`.

Use a slash for sub-folders:

::: code-group

```bash [Laravel (PHP)]
php artisan make:form Billing/UpdatePlanForm
# app/Forms/Billing/UpdatePlanForm.php, namespace App\Forms\Billing
```

```bash [Laravel Rust]
# Not supported: the name must be a Rust type name, such as UpdatePlanForm.
# Move the file into a sub-module yourself if you want one.
```

:::

The command refuses to overwrite an existing file.

## Language file

Publish the package's validation messages and attribute names to translate them:

::: code-group

```bash [Laravel (PHP)]
php artisan vendor:publish --tag=inertia-forms-lang
```

```bash [Laravel Rust]
# No language file: the messages are the `translations` field of
# src/config/inertia_forms.rs. See Laravel Messages.
```

:::

This creates `lang/vendor/inertia-forms/en/inertia-forms.php`. Add a folder per locale next to it. Button text, placeholders and calendar names are translated in JavaScript instead. See [Laravel Messages](/translations/laravel) and [Frontend Setup](/translations/frontend).

## Configuration

Publish the config file:

::: code-group

```bash [Laravel (PHP)]
php artisan vendor:publish --tag=inertia-forms-config
```

```bash [Laravel Rust]
laravel erag:install-inertia-forms --force
```

:::

This creates `config/inertia-forms.php` (in Laravel Rust, `src/config/inertia_forms.rs`, which you load in `src/app.rs`, see [Installation](/guide/installation)):

::: code-group

```php [Laravel (PHP)]
return [
    'throw_on_unauthorized' => false,

    'search' => [
        'uri' => '_inertia-forms/search',
        'middleware' => ['web', 'throttle:60,1'],
    ],

    'wizard' => [
        'uri' => '_inertia-forms/validate-step',
        'middleware' => ['web', 'throttle:60,1'],
    ],
];
```

```rust [Laravel Rust]
use erag_inertia_forms::{Config, Translations};
use laravel::config::Env;

pub fn inertia_forms(env: &Env) -> Config {
    Config {
        throw_on_unauthorized: env.get("INERTIA_FORMS_THROW_ON_UNAUTHORIZED").unwrap_or(false),

        search_uri: env
            .get("INERTIA_FORMS_SEARCH_URI")
            .unwrap_or_else(|| "_inertia-forms/search".to_owned()),
        search_per_minute: env.get("INERTIA_FORMS_SEARCH_PER_MINUTE").unwrap_or(60),

        wizard_uri: env
            .get("INERTIA_FORMS_WIZARD_URI")
            .unwrap_or_else(|| "_inertia-forms/validate-step".to_owned()),
        wizard_per_minute: env.get("INERTIA_FORMS_WIZARD_PER_MINUTE").unwrap_or(60),

        icons: Vec::new(),
        translations: Translations::default(),
    }
}
```

:::

### `throw_on_unauthorized`

**Default:** `false`

Controls what happens when a form whose [authorization](/concepts/authorization) check fails is serialized (passed to Inertia).

| Value | Behavior |
| ----- | -------- |
| `false` | The form serializes to an empty structure: no fieldsets, no data, `action: null`. |
| `true` | An `Illuminate\Auth\Access\AuthorizationException` is thrown (HTTP 403). |

This setting only affects serialization. `validate()` and `#[Validate]` always throw for unauthorized forms.

In Laravel Rust, `true` makes `to_props()` return a `403` error, and `validate()` always fails with `403` for unauthorized forms. The published config reads `INERTIA_FORMS_THROW_ON_UNAUTHORIZED` from `.env`.

### `search`

The endpoint that [`Combobox::searchUsing()`](/fields/combobox#searchusing-closure-callback) fields load options from.

| Key | Default | Purpose |
| --- | ------- | ------- |
| `uri` | `'_inertia-forms/search'` | The path of the `POST` endpoint (route name `inertia-forms.search`). |
| `middleware` | `['web', 'throttle:60,1']` | Middleware for the endpoint. Add `'auth'` when the options are private. |

Every request carries an encrypted form class, so only your form classes can be searched, and each form's `authorize()` checks still run.

In Laravel Rust, the endpoint is in the `web` middleware group, and the config has `search_uri` and `search_per_minute` (the throttle limit) instead of `middleware`. Only forms registered with `InertiaFormsServiceProvider::new().form::<…>()` can be searched, and the token holds the form's `KEY` rather than its type. To require a login, check it in the form's `authorize()`.

### `wizard`

The endpoint that [wizard](/concepts/wizard) forms call when the user presses **Continue**, to check the current step before moving on.

| Key | Default | Purpose |
| --- | ------- | ------- |
| `uri` | `'_inertia-forms/validate-step'` | The path of the `POST` endpoint (route name `inertia-forms.validate-step`). |
| `middleware` | `['web', 'throttle:60,1']` | Middleware for the endpoint. Add `'auth'` when the wizard is only for signed-in users. |

Like the search endpoint, each request carries an encrypted form class. The endpoint only answers for wizard forms, runs the form's `authorize()` check, validates the fields of one step, and returns `204` or the usual `422` errors. It never saves anything.

A busy wizard sends one request per **Continue**, so raise the `throttle` limit if users hit it.

In Laravel Rust, the config has `wizard_uri` and `wizard_per_minute` instead of `middleware`, the endpoint is in the `web` middleware group, and only wizard forms registered with the service provider answer, found by their `KEY`. Raise `wizard_per_minute` if users hit the limit.

---
title: 'Authorization'
description: 'Hide fields, fieldsets, or a whole form from users who should not see them with authorize(), authorizedWhen(), and authorizedUnless().'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-inertia-forms/docs/concepts/authorization.md
</div>


<div class="doc-category">Core Concepts</div>

# Authorization

Remove a field, a fieldset, or the whole form for users who shouldn't see it.

::: code-group

```php [Laravel (PHP)]
TextInput::make('salary')
    ->number()
    ->authorize(fn () => auth()->user()->can('manage-salaries'));
```

```rust [Laravel Rust]
TextInput::make("salary")
    .number()
    .authorize(user.can(SalaryPolicy::manage, ()).await?);
```

:::

**When to use:** admin-only fields, role-based sections, or forms that only some users may submit.

Authorization is different from [visibility](/concepts/visibility). Visibility depends on what the user types and is checked in the browser. Authorization is decided on the server, and unauthorized items **never reach the browser at all**.

## Examples

Each example is a live form built from the code below it, in PHP or Rust. The checks use plain booleans so the result is fixed; in your app they would come from the current user, as the comments show.

### Basic

`salary` fails its check, so it is missing from the preview and from the submitted data. `notes` passes because `authorizedUnless()` gets `false`.

<Example id="concepts/authorization/basic">

::: code-group

<<< @/../examples/concepts/authorization/basic.php#example [Laravel (PHP)]

<<< @/../examples/concepts/authorization/basic.rs#example [Laravel Rust]

:::

</Example>

### A whole fieldset

One check on the fieldset removes every field inside it. Only the Profile section is rendered.

<Example id="concepts/authorization/fieldset">

::: code-group

<<< @/../examples/concepts/authorization/fieldset.php#example [Laravel (PHP)]

<<< @/../examples/concepts/authorization/fieldset.rs#example [Laravel Rust]

:::

</Example>

### Advanced: role-based sections

The role is passed to the constructor, and the checks read it. The preview is built for an HR user: Compensation is shown, but `bonus_eligible` is removed because it also needs the admin role. Every check on an item must pass.

<Example id="concepts/authorization/roles">

::: code-group

<<< @/../examples/concepts/authorization/roles.php#example [Laravel (PHP)]

<<< @/../examples/concepts/authorization/roles.rs#example [Laravel Rust]

:::

</Example>

## Methods

All three methods accept a `bool` or a `Closure`. They are available on fields, fieldsets, and the form.

| Method | Passes when |
| ------ | ----------- |
| `authorize($check)` | the check is truthy |
| `authorizedWhen($check)` | the check is truthy (alias of `authorize()`) |
| `authorizedUnless($check)` | the check is falsy |

::: code-group

```php [Laravel (PHP)]
TextInput::make('internal_notes')->authorizedWhen($user->isStaff());

Toggle::make('featured')->authorizedUnless(fn () => $user->isGuest());
```

```rust [Laravel Rust]
TextInput::make("internal_notes").authorized_when(user.is_staff());

Toggle::make("featured").authorized_unless(user.is_guest());
```

:::

A closure receives the item it belongs to (the field, fieldset, or form) and is evaluated when the form is serialized or validated.

In Laravel Rust, the checks take a `bool`, so work it out before you build the field, from the user or the request.

You can call these methods more than once. **Every** check must pass.

::: code-group

```php [Laravel (PHP)]
Combobox::make('owner_id')
    ->authorize(fn () => auth()->check())
    ->authorize(fn () => auth()->user()->can('reassign', Post::class));
```

```rust [Laravel Rust]
Combobox::make("owner_id")
    .authorize(request.authenticated().await?)
    .authorize(user.can(PostPolicy::reassign, ()).await?);
```

:::

## Fields and fieldsets

An unauthorized field or fieldset is removed everywhere:

- it is not in the serialized schema,
- it has no initial value in `data()`,
- it gets no validation rules, so any submitted value is ignored by `validated()`,
- `getField('name')` returns `null`.

::: code-group

```php [Laravel (PHP)]
Fieldset::make('Admin')
    ->authorize(fn () => auth()->user()->isAdmin())
    ->fields([
        Toggle::make('is_verified'),
        Combobox::make('plan')->options(Plan::class),
    ]);
```

```rust [Laravel Rust]
Fieldset::make("Admin").authorize(user.is_admin()).fields(fields![
    Toggle::make("is_verified"),
    Combobox::make("plan").options(Plan::options()),
]);
```

:::

## The whole form

Call the methods on the form instance, or inside your class (for example in the constructor):

::: code-group

```php [Laravel (PHP)]
return Inertia::render('Settings/Billing', [
    'form' => BillingForm::make()->authorize($request->user()->can('update-billing')),
]);
```

```rust [Laravel Rust]
use laravel::inertia::{self, Page, props};

pub async fn edit(request: Request) -> laravel::Result<Page> {
    let form = BillingForm::make().authorize(request.can(BillingPolicy::update, ()).await?);

    Ok(inertia::render(
        "Settings/Billing",
        props! {
            form => form.to_props(&request).await?,
        },
    ))
}
```

:::

In Laravel Rust, the instance's `authorize()` takes a `bool`; inside the class, implement `Form::authorize`, which receives the request.

When the whole form is unauthorized:

- **Serialization** returns an empty form: no fieldsets, no data, and `action` set to `null`. The frontend renders nothing but the default submit button, and submitting does nothing because there is no action.
- **Validation** with `validate()` or `#[Validate]` throws an `AuthorizationException` (HTTP 403).

To throw instead of returning an empty form during serialization, enable `throw_on_unauthorized` in the [config](/reference/artisan-config#configuration):

::: code-group

```php [Laravel (PHP)]
// config/inertia-forms.php
'throw_on_unauthorized' => true,
```

```rust [Laravel Rust]
// src/app.rs (or set INERTIA_FORMS_THROW_ON_UNAUTHORIZED=true in .env)
use erag_inertia_forms::Config;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_config(|config, env| {
        config.set(crate::config::inertia_forms::inertia_forms(env));
        config.section_mut::<Config>().throw_on_unauthorized = true;
    })
}
```

:::

## Authorizing inside the class

Because the check is evaluated late, you can keep authorization inside `fields()`:

::: code-group

```php [Laravel (PHP)]
class PostForm extends Form
{
    public function fields(): array
    {
        return [
            TextInput::make('title')->required(),
            Toggle::make('pinned')->authorize(fn () => auth()->user()?->can('pin', Post::class) ?? false),
            Submit::make('Save'),
        ];
    }
}
```

```rust [Laravel Rust]
pub struct PostForm {
    /// Whether the user may pin posts, checked in the handler.
    pub can_pin: bool,
}

impl Form for PostForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("title").required(),
            Toggle::make("pinned").authorize(self.can_pin),
            Submit::make("Save"),
        ]
    }
}

// In the handler:
let can_pin = request.can(PostPolicy::pin, ()).await?;
FormInstance::new(PostForm { can_pin });
```

:::

In Laravel Rust, `fields()` can't reach the request, so check in the handler and pass the result in the form struct.

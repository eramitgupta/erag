---
title: 'Form Class'
description: 'Create a form class, list its fields, set the submit route or URL and HTTP method, and pass it to an Inertia page.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-inertia-forms/docs/concepts/form-class.md
</div>


<div class="doc-category">Core Concepts</div>

# Form Class

Every form is a class that extends `Erag\InertiaForms\Form` and implements one method: `fields()`. The [Introduction](/guide/introduction#how-it-fits-together) shows where the class sits between your controller and `<Form>`.

::: code-group

```php [Laravel (PHP)]
use Erag\InertiaForms\Fields\Submit;
use Erag\InertiaForms\Fields\TextInput;
use Erag\InertiaForms\Form;

class NewsletterForm extends Form
{
    protected ?string $actionRoute = 'newsletter.subscribe';

    public function fields(): array
    {
        return [
            TextInput::make('email')->email()->required(),
            Submit::make('Subscribe'),
        ];
    }
}
```

```rust [Laravel Rust]
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct NewsletterForm;

impl Form for NewsletterForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("email").email().required(), Submit::make("Subscribe")]
    }

    fn settings(&self) -> Settings {
        Settings::new().route(newsletter::subscribe, ())
    }
}
```

:::

`fields()` returns a list of fields and [fieldsets](/concepts/fieldsets). Returning anything else throws a `LogicException`.

## Examples

Each example is a live form built from the code below it, in PHP or Rust. Fill it in and press submit to see the data your controller would receive.

### Basic

The smallest useful form: a target URL, one field and a button.

<Example id="concepts/form-class/basic">

::: code-group

<<< @/../examples/concepts/form-class/basic.php#example [Laravel (PHP)]

<<< @/../examples/concepts/form-class/basic.rs#example [Laravel Rust]

:::

</Example>

### Options on the instance

Everything set as a property can also be chained on the instance. Here the form sends a `PUT` to a plain URL, clears itself after success, and uses a teal accent.

<Example id="concepts/form-class/options">

::: code-group

<<< @/../examples/concepts/form-class/options.php#example [Laravel (PHP)]

<<< @/../examples/concepts/form-class/options.rs#example [Laravel Rust]

:::

</Example>

### Advanced: constructor arguments

`make()` passes its arguments to the constructor, so one class can serve different contexts. The role list comes from outside, and `when()` adds the help text only when admins can be invited.

<Example id="concepts/form-class/constructor">

::: code-group

<<< @/../examples/concepts/form-class/constructor.php#example [Laravel (PHP)]

<<< @/../examples/concepts/form-class/constructor.rs#example [Laravel Rust]

:::

</Example>

## Creating an instance

Use the static `make()` helper or `new`. Both work the same.

::: code-group

```php [Laravel (PHP)]
$form = NewsletterForm::make();
```

```rust [Laravel Rust]
let form = NewsletterForm::make();
```

:::

`make()` forwards its arguments to the constructor, so you can give your form a constructor:

::: code-group

```php [Laravel (PHP)]
class InviteForm extends Form
{
    public function __construct(private Team $team) {}

    public function fields(): array
    {
        return [
            Combobox::make('role')->options($this->team->roles()->pluck('name', 'id')),
        ];
    }
}

InviteForm::make($team);
```

```rust [Laravel Rust]
use erag_inertia_forms::FormInstance;
use laravel::inertia::{self, Page, props};

pub struct InviteForm {
    pub roles: Vec<Role>,
}

impl Form for InviteForm {
    fn fields(&self) -> Vec<Item> {
        let roles: Vec<_> = self.roles.iter().map(|role| (role.id, role.name.clone())).collect();

        fields![Combobox::make("role").options(roles)]
    }
}

// fields() can't wait for the database, so the handler loads the team's roles first.
pub async fn create(team: Team, request: Request) -> laravel::Result<Page> {
    let roles = team.roles().get().await?;
    let form = FormInstance::new(InviteForm { roles });

    Ok(inertia::render(
        "Teams/Invite",
        props! {
            form => form.to_props(&request).await?,
        },
    ))
}
```

:::

In Laravel Rust, `make()` takes no arguments: give the struct fields, fill them in the handler, and build the form with `FormInstance::new(...)`.

When the form is resolved from the container (for example with the [`#[Validate]`](/concepts/validation#the-validate-attribute) attribute), constructor dependencies are injected by Laravel.

## Passing it to a page

A form is `Arrayable` and `JsonSerializable`. Pass the instance as an Inertia prop:

::: code-group

```php [Laravel (PHP)]
return Inertia::render('Newsletter', [
    'form' => NewsletterForm::make(),
]);
```

```rust [Laravel Rust]
use laravel::inertia::{self, Page, props};

pub async fn create(request: Request) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Newsletter",
        props! {
            form => NewsletterForm::make().to_props(&request).await?,
        },
    ))
}
```

:::

In Laravel Rust, the prop is the value `to_props(&request).await?` returns.

The prop arrives in the page as a `FormSchema` object. See [Serialized Schema](/reference/schema) for its shape.

## Where the form submits

### Named route

Set the `$actionRoute` property, or call `route()`. The HTTP method is read from the route itself, so a `Route::put()` route submits with `PUT`.

::: code-group

```php [Laravel (PHP)]
protected ?string $actionRoute = 'posts.store';
```

```rust [Laravel Rust]
fn settings(&self) -> Settings {
    Settings::new().route(posts::store, ())
}
```

:::

::: code-group

```php [Laravel (PHP)]
EditPostForm::make()->route('posts.update', $post);
EditPostForm::make()->route('posts.update', ['post' => $post]);
```

```rust [Laravel Rust]
let post = Post::find_or_fail(1).await?;

EditPostForm::make().route(posts::update, post.id).put();
EditPostForm::make().route(posts::update, [("post", post.id)]).put();
```

:::

In Laravel Rust, a route doesn't set the method, so add `.put()` or `.patch()` for an update route.

The second argument is the route parameters. A single value is wrapped in an array for you.

You can also set default parameters with the `$actionRouteParameters` property.

### Plain URL

Set `$actionUrl` or call `url()`. Calling `url()` clears any named route.

::: code-group

```php [Laravel (PHP)]
protected ?string $actionUrl = '/api/feedback';
```

```rust [Laravel Rust]
fn settings(&self) -> Settings {
    Settings::new().url("/api/feedback")
}
```

:::

::: code-group

```php [Laravel (PHP)]
FeedbackForm::make()->url('/api/feedback')->put();
```

```rust [Laravel Rust]
FeedbackForm::make().url("/api/feedback").put();
```

:::

### HTTP method

When you use a URL, the method defaults to `post`. Change it with `method()` or one of the shortcuts:

| Method           | Sets method to |
| ---------------- | -------------- |
| `->post()`       | `post`         |
| `->put()`        | `put`          |
| `->patch()`      | `patch`        |
| `->delete()`     | `delete`       |
| `->method('get')`| any verb, lowercased |

You can also set the `$method` property. For named routes, the explicit method is ignored because the route decides.

In Laravel Rust, set it in `settings()`, as in `Settings::new().put()`, and it applies to named routes too.

::: tip File uploads with PUT or PATCH
When a form has a [file upload](/fields/file-upload) and uses `put`, `patch`, or `delete`, the frontend sends a `POST` request with a `_method` field. Laravel treats it as the original method. You don't need to do anything.
:::

## Form options

| Method / property                          | Default | What it does |
| ------------------------------------------ | ------- | ------------ |
| `scrollToFirstError(bool $scroll = true)` / `$scrollToFirstError` | `true`  | After a failed submit, scroll to and focus the first invalid field. |
| `resetOnSuccess(bool $reset = true)` / `$resetOnSuccess`         | `false` | Reset the form data to its initial values after a successful submit. |
| `class(?string $class)` / `$class`                                | `null`  | Extra CSS classes on the `<form>` element. |
| `accent(?string $color)` / `$accent`                              | `null`  | Accent color for this form's buttons, focus rings, and selected states, like `'#0f766e'`. `null` keeps the default indigo. See [Styling](/frontend/styling#accent-color). |
| `wizard(bool $wizard = true, ?string $nextLabel = null, ?string $backLabel = null)` / `$wizard` | `false` | Show one fieldset at a time as a step, with Back and Continue buttons and a server check per step. See [Wizard](/concepts/wizard). |

::: code-group

```php [Laravel (PHP)]
ContactForm::make()
    ->resetOnSuccess()
    ->scrollToFirstError(false)
    ->class('max-w-xl')
    ->accent('#0f766e');
```

```rust [Laravel Rust]
ContactForm::make()
    .reset_on_success(true)
    .scroll_to_first_error(false)
    .class("max-w-xl")
    .accent("#0f766e");
```

:::

Or as properties:

::: code-group

```php [Laravel (PHP)]
class ContactForm extends Form
{
    protected bool $resetOnSuccess = true;

    protected ?string $class = 'max-w-xl';

    protected ?string $accent = '#0f766e';
}
```

```rust [Laravel Rust]
fn settings(&self) -> Settings {
    Settings::new()
        .reset_on_success(true)
        .class("max-w-xl")
        .accent("#0f766e")
}
```

:::

## Helpful methods

| Method | Returns |
| ------ | ------- |
| `getAction()` | The resolved URL, or `null` if no route or URL is set. |
| `getMethod()` | The lowercase HTTP method. |
| `getFields()` | Authorized top-level fields and fieldsets. |
| `getFieldsets()` | Authorized items, with loose fields grouped into unnamed fieldsets. |
| `getField(string $name)` | A single authorized field by name, or `null`. |
| `data()` | The initial values (bound model, defaults, or empty values). |
| `rules(?array $data = null)` | Validation rules for the fields visible with that data. |
| `hasFiles()` | `true` when the form contains a file upload. |
| `getModel()` | The bound model or array. |

In Laravel Rust, the form instance has `settings().action()`, `settings().method_name()`, `fieldsets()`, `field(name)`, `data()`, `rules(&data)` and `has_files()`, and no `getModel()`.

## Conditional building

Forms and fields use Laravel's `Conditionable` and `Tappable` traits, so `when()`, `unless()`, and `tap()` are available:

::: code-group

```php [Laravel (PHP)]
ProfileForm::make()
    ->when($user->isAdmin(), fn (ProfileForm $form) => $form->resetOnSuccess());

TextInput::make('nickname')
    ->when($locked, fn (TextInput $field) => $field->disabled());
```

```rust [Laravel Rust]
let mut form = ProfileForm::make();
if user.is_admin() {
    form = form.reset_on_success(true);
}

let locked = true;
TextInput::make("nickname").when(locked, |field| field.disabled());
```

:::

Fields and fieldsets are also `Macroable`, so you can add your own fluent helpers with `Field::macro()`.

In Laravel Rust, fields have `when()`, a form uses a plain `if`, and your own helpers go in an extension trait.

## Common field methods

Every field (except where noted on its page) supports these methods:

| Method | Description |
| ------ | ----------- |
| `make(string $name)` | Create the field. The name is the key in the form data. Dot notation (`address.city`) creates nested data. |
| `label(?string $label)` | Label text. Defaults to a readable version of the name (`first_name` → "First name"). |
| `help(?string $help)` | Help text shown under the control. |
| `placeholder(?string $placeholder)` | Placeholder text. |
| `default(mixed $value)` | Initial value when nothing is bound. A closure is called lazily. |
| `required(bool $required = true)` | Adds the `required` rule and a `*` marker. Without it, the field gets `nullable`. |
| `disabled(bool $disabled = true)` | Disable the control. |
| `readonly(bool $readonly = true)` | Make the control read-only. |
| `autofocus(bool $autofocus = true)` | Focus the control on page load. |
| `columnSpan(?int $columns)` | How many grid columns the field spans inside its fieldset. |
| `class(?string $class)` | Extra CSS classes on the field wrapper. |
| `rules(string\|array $rules)` / `rule($rule)` | Add validation rules. See [Validation](/concepts/validation). |
| `visibleWhen(...)` / `hiddenWhen(...)` | See [Conditional Visibility](/concepts/visibility). |
| `clearWhenHidden(bool $clear = true)` | Reset the value to empty when the field is hidden in the browser. |
| `clearable(bool $clearable = true)` | Show a × button that empties the value. Used by [TextInput](/fields/text-input#clearable-bool-clearable-true), [Combobox](/fields/combobox#clearable-bool-clearable-true), [DatePicker](/fields/date-picker#clearable-bool-clearable-true), [TimePicker](/fields/time-picker#clearable-bool-clearable-true), and [ColorPicker](/fields/color-picker#clearable-bool-clearable-true); other fields ignore it. |
| `authorize(...)` / `authorizedWhen(...)` / `authorizedUnless(...)` | See [Authorization](/concepts/authorization). |

In Laravel Rust, `required()`, `disabled()`, `readonly()`, `autofocus()`, `clear_when_hidden()` and `clearable()` take no argument, `default()` takes a value rather than a closure, and `rules()` takes a list of `Rule`s.

::: code-group

```php [Laravel (PHP)]
TextInput::make('billing.first_name')
    ->label('First name')
    ->placeholder('Jane')
    ->help('As printed on your card.')
    ->required()
    ->columnSpan(2);
```

```rust [Laravel Rust]
TextInput::make("billing.first_name")
    .label("First name")
    .placeholder("Jane")
    .help("As printed on your card.")
    .required()
    .column_span(2);
```

:::

---
title: 'Combobox'
description: 'A custom dropdown for one or many values, with search, option descriptions, chips, a clear button, and options from arrays or enums.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-inertia-forms/docs/fields/combobox.md
</div>


<div class="doc-category">Fields</div>

# Combobox

`Erag\InertiaForms\Fields\Combobox` renders a dropdown list for one value or, with `multiple()`, several. The dropdown is built into the package with Tailwind CSS instead of using the browser's `<select>`, so it can show option descriptions, a check mark on selected options, removable chips, and a search box, and it looks the same in every browser.

**When to use:** picking one or more values from a list. Use `searchable()` once the list gets long. If users should type free-form values, use [Tags Input](/fields/tags-input).

::: tip `Select` still works
`Erag\InertiaForms\Fields\Select` is an alias of `Combobox`, so existing forms keep working without changes. Both serialize with the component name `Combobox`. The rest of this page uses `Combobox`.
:::

## Examples

Each example is a live form built from the code below it, in PHP or Rust. Fill it in and press submit to see the data your controller would receive.

### Basic

One required value from a key → label array.

<Example id="fields/combobox/basic">

::: code-group

<<< @/../examples/fields/combobox/basic.php#example [Laravel (PHP)]

<<< @/../examples/fields/combobox/basic.rs#example [Laravel Rust]

:::

</Example>

### Descriptions and clearing

Options given as arrays can carry a description and a `disabled` flag. `clearable()` adds a × button that resets the value to `null`.

<Example id="fields/combobox/descriptions">

::: code-group

<<< @/../examples/fields/combobox/descriptions.php#example [Laravel (PHP)]

<<< @/../examples/fields/combobox/descriptions.rs#example [Laravel Rust]

:::

</Example>

### Advanced: searchable and multiple

A searchable single choice, and a `multiple()` field that shows picked options as chips. Typing filters by label and description.

For lists too long to send with the page, such as users or products, use [`searchUsing()`](#searchusing-closure-callback) to load options from the server as the user types. It needs a server round trip, so it can't run in this static preview.

<Example id="fields/combobox/multiple-searchable">

::: code-group

<<< @/../examples/fields/combobox/multiple-searchable.php#example [Laravel (PHP)]

<<< @/../examples/fields/combobox/multiple-searchable.rs#example [Laravel Rust]

:::

</Example>

## How it works

- Click the field (or press Enter, Space, or Arrow Down while it has focus) to open the list.
- Each option shows its label and, when set, its description on a second line. Selected options have a check mark and their description turns the accent color.
- In single mode, picking an option closes the list. With `searchable()`, the picked option shows as a chip and the search box stays empty, ready for a new search. In `multiple()` mode the list stays open, and picked options appear as chips in the field, each with its own × button.
- Disabled options are dimmed and can't be picked.
- Click outside, press Escape, or Tab away to close. When there is no room below, the list opens above the field.

### Keyboard

| Key | Action |
| --- | ------ |
| Arrow Down / Up | Open the list, then move through the options |
| Home / End | Jump to the first / last option |
| Enter | Pick the highlighted option (or toggle it with `multiple()`) |
| Space | Same as Enter, unless the field is `searchable()` (then it types a space) |
| Backspace | With an empty search box: remove the last chip with `multiple()`, or clear the value of a `clearable()` single combobox |
| Escape | Close the list |

## Methods

All [common field methods](/concepts/form-class#common-field-methods) are available, plus:

### `options(mixed $options)`

The list of choices. See [Option formats](#option-formats) below.

::: code-group

```php [Laravel (PHP)]
Combobox::make('status')->options(['draft' => 'Draft', 'published' => 'Published']);
```

```rust [Laravel Rust]
Combobox::make("status").options([("draft", "Draft"), ("published", "Published")]);
```

:::

### `multiple(bool $multiple = true)`

Allow more than one value. The value becomes an array, and selected options show as chips.

::: code-group

```php [Laravel (PHP)]
Combobox::make('languages')->multiple()->options(['en' => 'English', 'hi' => 'Hindi', 'fr' => 'French']);
```

```rust [Laravel Rust]
Combobox::make("languages")
    .multiple()
    .options([("en", "English"), ("hi", "Hindi"), ("fr", "French")]);
```

:::

### `searchable(bool $searchable = true)`

Turn the field into a search box. Typing filters the list by label and description (case-insensitive), and "No results" is shown when nothing matches. Use it once a list gets long.

::: code-group

```php [Laravel (PHP)]
Combobox::make('timezone')->searchable()->options(timezone_identifiers_list());

Combobox::make('skills')->multiple()->searchable()->options(['Laravel', 'Vue', 'React', 'Svelte']);
```

```rust [Laravel Rust]
Combobox::make("timezone").searchable().options(
    laravel::time::tz::db()
        .available()
        .map(|name| name.to_string())
        .collect::<Vec<_>>(),
);

Combobox::make("skills")
    .multiple()
    .searchable()
    .options(["Laravel", "Vue", "React", "Svelte"]);
```

:::

### `clearable(bool $clearable = true)`

Show a × button in the field once something is selected. Clicking it resets the value to `null` (or `[]` with `multiple()`).

::: code-group

```php [Laravel (PHP)]
Combobox::make('assignee')->options($users)->clearable();
```

```rust [Laravel Rust]
let users = User::all().await?;

Combobox::make("assignee").options(json!(users)).clearable();
```

:::

### `placeholder(?string $placeholder)`

Text shown while nothing is selected. Defaults to "Select an option", or "Search…" for a searchable combobox.

::: code-group

```php [Laravel (PHP)]
Combobox::make('role')->placeholder('Choose a role')->options([...]);
```

```rust [Laravel Rust]
Combobox::make("role")
    .placeholder("Choose a role")
    .options([("admin", "Admin"), ("editor", "Editor")]);
```

:::

### `searchUsing(Closure $callback)`

Load options from the server as the user types, for lists that are too long to send with the page, like users or products. The callback receives the search text (an empty string when the list first opens) and returns options in any [option format](#option-formats). It also makes the field `searchable()`.

::: code-group

```php [Laravel (PHP)]
use App\Models\User;

Combobox::make('author_id')
    ->label('Author')
    ->searchUsing(fn (string $search) => User::query()
        ->where('name', 'like', "%{$search}%")
        ->orderBy('name')
        ->limit(20)
        ->get()
        ->map(fn (User $user) => [
            'value' => $user->id,
            'label' => $user->name,
            'description' => $user->email,
        ]))
    ->selectedOptionsUsing(fn (array $ids) => User::whereIn('id', $ids)
        ->get()
        ->map(fn (User $user) => [
            'value' => $user->id,
            'label' => $user->name,
            'description' => $user->email,
        ]));
```

```rust [Laravel Rust]
use erag_inertia_forms::SelectOption;

use crate::models::User;

Combobox::make("author_id")
    .label("Author")
    .search_using(|search: String| async move {
        User::query()
            .filter(User::name.contains(search))
            .order_by(User::name)
            .limit(20)
            .get()
            .await
            .map(|users| {
                users
                    .iter()
                    .map(|user| SelectOption::new(user.id, &user.name).description(&user.email))
                    .collect::<Vec<_>>()
            })
    })
    .selected_options_using(|ids: Vec<Value>| async move {
        let ids: Vec<i64> = ids
            .iter()
            .filter_map(|id| id.as_i64().or_else(|| id.as_str()?.parse().ok()))
            .collect();

        User::query().filter(User::id.is_in(ids)).get().await.map(|users| {
            users
                .iter()
                .map(|user| SelectOption::new(user.id, &user.name).description(&user.email))
                .collect::<Vec<_>>()
        })
    });
```

:::

- You don't write a route. The package registers one endpoint (`POST /_inertia-forms/search`). Each request carries an encrypted form class name, so only your own form classes can be searched, and the form's and field's [authorization](/concepts/authorization) checks run on every request.
- In Laravel Rust, give the form a key, as in `const KEY: &str = "post";`, and register it with the service provider, as in `InertiaFormsServiceProvider::new().form::<PostForm>()`, so the endpoint can build it. The token holds only the key (see [Installation](/guide/installation)).
- Requests wait until the user pauses typing (250 ms), and older requests are cancelled. "Searching…" shows while the first results load.
- The endpoint rebuilds the form with `YourForm::make()`, so the callback must not depend on a bound model or constructor arguments.
- Only top-level fields can search remotely. A `searchUsing()` combobox inside a [Blocks](/fields/blocks) or [Repeater](/fields/repeater) item is not supported yet.

### `selectedOptionsUsing(Closure $callback)`

Return the options for the given values (an array of the selected values). It is used to:

- show the label of the current value when the form is rendered, e.g. when [binding a model](/concepts/model-binding);
- validate submitted values: a value is only accepted when this callback returns it.

Without it, a remote combobox has no options rule, so add your own, for example `->rule('exists:users,id')`.

## Option formats

`options()` accepts many shapes. They are all turned into a list of `value`, `label`, `description`, and `disabled`.

**Key → label array**

::: code-group

```php [Laravel (PHP)]
->options(['admin' => 'Administrator', 'editor' => 'Editor'])
// value "admin", label "Administrator"
```

```rust [Laravel Rust]
Combobox::make("role").options([("admin", "Administrator"), ("editor", "Editor")]);
// value "admin", label "Administrator"
```

:::

**Plain list** (value and label are the same)

::: code-group

```php [Laravel (PHP)]
->options(['S', 'M', 'L', 'XL'])
```

```rust [Laravel Rust]
Combobox::make("size").options(["S", "M", "L", "XL"]);
```

:::

**List of arrays** with `value`/`label` (or `id`/`name`), plus optional `description` and `disabled`

::: code-group

```php [Laravel (PHP)]
->options([
    ['value' => 'basic', 'label' => 'Basic'],
    ['value' => 'pro', 'label' => 'Pro', 'description' => 'For growing teams'],
    ['value' => 'legacy', 'label' => 'Legacy', 'disabled' => true],
])
```

```rust [Laravel Rust]
Combobox::make("plan").options(json!([
    {"value": "basic", "label": "Basic"},
    {"value": "pro", "label": "Pro", "description": "For growing teams"},
    {"value": "legacy", "label": "Legacy", "disabled": true},
]));
```

:::

**Collections and query results**

::: code-group

```php [Laravel (PHP)]
->options(Category::pluck('name', 'id'))           // id => name
->options(User::all(['id', 'name']))                // uses id and name
```

```rust [Laravel Rust]
let categories: Vec<_> = Category::all().await?.into_iter().map(|c| (c.id, c.name)).collect();

Combobox::make("category_id").options(categories); // id => name
Combobox::make("author_id").options(json!(User::all().await?)); // uses id and name
```

:::

**Enum class**

::: code-group

```php [Laravel (PHP)]
enum Plan: string
{
    case Free = 'free';
    case Team = 'team';

    public function label(): string
    {
        return ucfirst($this->value).' plan';
    }
}

->options(Plan::class)
// value "free", label "Free plan"
```

```rust [Laravel Rust]
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Plan {
    Free,
    Team,
}

impl Choice for Plan {
    fn cases() -> Vec<Self> {
        vec![Self::Free, Self::Team]
    }

    fn label(&self) -> String {
        match self {
            Self::Free => "Free plan".into(),
            Self::Team => "Team plan".into(),
        }
    }
}

Combobox::make("plan").options(Plan::options());
// value "free", label "Free plan"
```

:::

Backed enums use their value; pure enums use the case name. If the enum has a `label()` method it is used, otherwise the label is made from the case name (`InProgress` → "In progress"). A `description()` method, if present, fills the description.

In Laravel Rust, the enum implements `Choice` and you pass `Plan::options()`: a case's value is what it serializes to, and `label()` and `description()` work as above.

**Closure** (resolved when needed)

::: code-group

```php [Laravel (PHP)]
->options(fn () => Tag::orderBy('name')->pluck('name', 'id'))
```

```rust [Laravel Rust]
let tags: Vec<_> = Tag::query()
    .order_by(Tag::name)
    .get()
    .await?
    .into_iter()
    .map(|tag| (tag.id, tag.name))
    .collect();

Combobox::make("tag_id").options(tags);
```

:::

In Laravel Rust, `options()` takes the options when the field is built, so load them first.

Descriptions are shown under the label in the Combobox list, and by [Radio](/fields/radio) and [CheckboxGroup](/fields/checkbox-group) as cards.

## Validation rules

With `searchUsing()`, the options rule below is replaced by a check against `selectedOptionsUsing()` (or left out when that callback isn't set).

| Configuration | Rules |
| ------------- | ----- |
| single | `Rule::in(<option values>)` |
| `multiple()` | `array` on `name`, and `Rule::in(<option values>)` on `name.*` |

::: code-group

```php [Laravel (PHP)]
Combobox::make('tags')->multiple()->options(['a', 'b']);
// 'tags'   => ['nullable', 'array']
// 'tags.*' => [Rule::in(['a', 'b'])]
```

```rust [Laravel Rust]
Combobox::make("tags").multiple().options(["a", "b"]);
// "tags"   => [nullable, array]
// "tags.*" => [one_of(["a", "b"])]
```

:::

Your own rules from `->rules()` / `->rule()` are added to `name` (not to `name.*`).

::: tip Disabled options
Disabled options can't be picked in the UI, and their values are left out of the `in` rule, so the server rejects them too.
:::

## Value

- Single: the selected option value. Empty value: `null`.
- `multiple()`: an array of option values. Empty value: `[]`.

Option values keep their type (numbers stay numbers) when the user picks them.

## Standalone use

::: code-group

```vue [Vue]
<Combobox v-model="country" :field="countryField" id="country" :disabled="false" />
```

```tsx [React]
<Combobox field={countryField} id="country" value={country} disabled={false} onChange={setCountry} />
```

```svelte [Svelte]
<Combobox field={countryField} id="country" bind:value={country} disabled={false} />
```

:::

The component shows the search box when `field.searchable` is `true`. The packages also export it as `Select`, so older imports keep working. See [Standalone Components](/frontend/standalone).

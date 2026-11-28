---
title: "Laravel pt_BR: Validation Messages in Portuguese"
headline: "Laravel in Brazilian Portuguese (pt_BR): Validation, Auth and Page Translations"
description: "Laravel pt_BR translations in Inertia React: set APP_LOCALE=pt_BR, share Brazilian Portuguese validation and auth messages with syncLangFiles() and reactLang()."
date: 2026-10-25
package: laravel-lang-sync-inertia
category: Tutorial
tags: [laravel, inertia, translations, portuguese]
image: /images/laravel-portuguese-brazil-translation.jpg
---
<div style="display:none" hidden aria-hidden="true" data-nosnippet>
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/blog/docs/laravel-portuguese-brazil-translation.md
</div>

![Brazilian Portuguese login form with an e-mail validation error and a reactLang() call in React](/images/laravel-portuguese-brazil-translation.jpg)

Brazilian Portuguese is its own locale in Laravel, separate from the Portuguese of Portugal. Brazilians log in with a "senha" as a "usuário"; in Portugal it's a "palavra-passe" and a "utilizador", and laravel-lang/lang keeps the two in different folders. So the code is `pt_BR`, written with an underscore: set `APP_LOCALE=pt_BR` and keep your files in `lang/pt_BR`. For Inertia React pages, Laravel Lang Sync Inertia's `syncLangFiles()` sends those Brazilian lines as props, and `reactLang()` reads them in your components.

Install it now:

```bash
composer require erag/laravel-lang-sync-inertia
npm install @erag/lang-sync-inertia
php artisan erag:install-lang
```

Laravel Lang Sync Inertia has more than 50,000 installs on Packagist (as of November 2026). The last command publishes `config/inertia-lang.php`, which points the package at your `lang` folder.

This guide builds a checkout page for a Brazilian online store, with a CPF field and prices in reais, using Laravel 13, Inertia v3 and React 19. The Portuguese lines are copied from real Laravel language files.

## The short version

1. Install Laravel Lang Sync Inertia and run `php artisan erag:install-lang`.
2. Set `APP_LOCALE=pt_BR` in `.env`. Underscore, not hyphen.
3. Keep your Brazilian Portuguese files in `lang/pt_BR`.
4. Share `locale` (`pt_BR`) and `intlLocale` (`pt-BR`) from `HandleInertiaRequests`.
5. Call `syncLangFiles()` in a middleware and in the checkout controller.
6. Put your CPF messages in your own `lang/pt_BR/checkout.php`.
7. Read everything in React with `reactLang()` and format R$ prices with `Intl`.
8. Add a language switcher, export to JSON with `erag:generate-lang` if you like, and test with Pest.

## Why does pt_BR need an underscore in Laravel but a hyphen in React?

Start with `.env`:

```text
APP_LOCALE=pt_BR
APP_FALLBACK_LOCALE=en
APP_FAKER_LOCALE=pt_BR
```

Laravel uses the locale as a folder name. `syncLangFiles('validation')` reads `lang/{locale}/validation.php`, with `{locale}` taken from `App::getLocale()` at the moment of the call. With `pt_BR`, that's `lang/pt_BR/validation.php`. Write `pt-BR` instead and it looks for `lang/pt-BR`, finds nothing, and shares an empty group. There's no frontend fallback, so React shows raw keys. Laravel's own messages fall back to English.

The browser wants the opposite. `Intl` only accepts language tags with a hyphen, and this line throws "RangeError: Incorrect locale information provided":

```ts
new Intl.NumberFormat('pt_BR'); // RangeError
new Intl.NumberFormat('pt-BR'); // works
```

So share both spellings from `app/Http/Middleware/HandleInertiaRequests.php`:

```php
public function share(Request $request): array
{
    return [
        ...parent::share($request),
        'locale' => fn () => app()->getLocale(),
        'intlLocale' => fn () => str_replace('_', '-', app()->getLocale()),
    ];
}
```

`locale` is `pt_BR`, for anything you send back to Laravel. `intlLocale` is `pt-BR`, for `Intl` in React. The Laravel starter kits use the same `str_replace()` for the `<html lang>` tag. Carbon on the server accepts either form.

`APP_FAKER_LOCALE=pt_BR` is a bonus: Faker's Brazilian provider has `cpf()`, which the tests at the end use to generate valid numbers.

If your Brazilian Portuguese files come from laravel-lang/lang, install them with the underscore code:

```bash
composer require --dev laravel-lang/lang && php artisan lang:add pt_BR
```

## pt_BR or pt: which folder will syncLangFiles() read?

Exactly one: the folder that matches `App::getLocale()`. That matters for Portuguese, because translations from laravel-lang/lang come in two flavors, `pt` for Portugal and `pt_BR` for Brazil, and the words differ:

- The pt_BR auth file says "A senha está errada." The pt one says "A palavra-passe está errada."
- The pt_BR passwords file says "Não existe nenhum usuário com o e-mail indicado." The pt one says "Não existe nenhum utilizador com o e-mail indicado."
- The pt_BR validation file says "Falha no upload do arquivo :attribute." The pt one says "O upload do ficheiro :attribute falhou."

A Brazilian customer who reads "palavra-passe" knows the shop wasn't built for them. `syncLangFiles()` never mixes folders and never falls back from `pt_BR` to `pt`. Laravel doesn't either: a line missing from `lang/pt_BR` goes straight to `APP_FALLBACK_LOCALE`. So pick `pt_BR` for a Brazilian app. If you serve both countries, add both codes to your supported list and make sure every group you sync exists in both folders.

## Share pt_BR translations with every React page

A middleware sets the language for each request, then shares the groups every page needs. Here it reads the visitor's choice from the session and defaults to `APP_LOCALE`:

```bash
php artisan make:middleware SetLocale
```

```php
<?php

namespace App\Http\Middleware;

use Closure;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\App;
use Symfony\Component\HttpFoundation\Response;

class SetLocale
{
    /**
     * @var array<int, string>
     */
    public const SUPPORTED = ['pt_BR', 'en'];

    public function handle(Request $request, Closure $next): Response
    {
        $locale = $request->session()->get('locale', config('app.locale'));

        App::setLocale(in_array($locale, self::SUPPORTED, true) ? $locale : config('app.locale'));

        syncLangFiles('actions');

        return $next($request);
    }
}
```

`syncLangFiles()` must come after `App::setLocale()`. It reads the locale when you call it and loads each file once per request, so an early call locks in the wrong language. Register the middleware first in the web group in `bootstrap/app.php`:

```php
$middleware->web(append: [
    \App\Http\Middleware\SetLocale::class,
    // ...the starter kit's existing middleware
]);
```

The `actions` group is your button text, one small file per language:

```php
<?php

// lang/pt_BR/actions.php

return [
    'cancel' => 'Cancelar',
    'submit' => 'Enviar',
];
```

```php
<?php

// lang/en/actions.php

return [
    'cancel' => 'Cancel',
    'submit' => 'Submit',
];
```

Every Inertia page now gets `lang.actions` in the visitor's language. No JSON copy of your translations, no second set of files to keep in sync.

## Add CPF validation messages in your own lang file

A Brazilian checkout needs the customer's CPF, the 11-digit tax number. No framework file has messages for it, so write your own group. Keep it next to the others in `lang/pt_BR`:

```php
<?php

// lang/pt_BR/checkout.php

return [
    'cpf' => [
        'label' => 'CPF',
        'format' => 'O formato de :attribute não é válido.',
        'invalid' => 'O campo :attribute é inválido.',
    ],
];
```

```php
<?php

// lang/en/checkout.php

return [
    'cpf' => [
        'label' => 'CPF',
        'format' => 'The :attribute format is invalid.',
        'invalid' => 'The :attribute is invalid.',
    ],
];
```

The two Portuguese lines reuse the wording of the pt_BR validation file, so they sound like the rest of your messages. Because `checkout.php` is your own file, no translation update will ever touch it, and `syncLangFiles('checkout')` sends it to React like any other group.

Now the rule. It checks the format first, then the two check digits at the end of every CPF:

```bash
php artisan make:rule Cpf
```

```php
<?php

namespace App\Rules;

use Closure;
use Illuminate\Contracts\Validation\ValidationRule;

class Cpf implements ValidationRule
{
    public function validate(string $attribute, mixed $value, Closure $fail): void
    {
        if (! is_string($value) || ! preg_match('/^\d{3}\.?\d{3}\.?\d{3}-?\d{2}$/', $value)) {
            $fail('checkout.cpf.format')->translate();

            return;
        }

        if (! $this->hasValidCheckDigits(preg_replace('/\D/', '', $value))) {
            $fail('checkout.cpf.invalid')->translate();
        }
    }

    private function hasValidCheckDigits(string $digits): bool
    {
        if (preg_match('/^(\d)\1{10}$/', $digits)) {
            return false;
        }

        foreach ([9, 10] as $position) {
            $sum = 0;

            for ($index = 0; $index < $position; $index++) {
                $sum += (int) $digits[$index] * ($position + 1 - $index);
            }

            if ((int) $digits[$position] !== ($sum * 10) % 11 % 10) {
                return false;
            }
        }

        return true;
    }
}
```

`->translate()` turns the key into the line for the active locale. The form request gives the field its display name from the same file, so `:attribute` becomes "CPF":

```php
<?php

namespace App\Http\Requests;

use App\Rules\Cpf;
use Illuminate\Foundation\Http\FormRequest;

class StoreCheckoutRequest extends FormRequest
{
    public function authorize(): bool
    {
        return true;
    }

    /**
     * @return array<string, array<int, mixed>>
     */
    public function rules(): array
    {
        return [
            'name' => ['required', 'string', 'max:255'],
            'email' => ['required', 'email'],
            'phone' => ['required', 'string', 'max:20'],
            'cpf' => ['required', new Cpf],
        ];
    }

    /**
     * @return array<string, string>
     */
    public function attributes(): array
    {
        return [
            'cpf' => __('checkout.cpf.label'),
        ];
    }
}
```

A typo now reads "O formato de CPF não é válido." and a wrong number reads "O campo CPF é inválido."

## Show pt_BR labels, errors and R$ prices in a React checkout

The other field names live in the `attributes` array of your Brazilian Portuguese validation file. The validator puts them into messages, and React uses them as labels:

```php
<?php

// lang/pt_BR/validation.php (excerpt)

return [
    'email' => 'O campo :attribute não contém um endereço de e-mail válido.',
    'required' => 'É obrigatória a indicação de um valor para o campo :attribute.',
    // ...

    'attributes' => [
        'date' => 'data',
        'email' => 'e-mail',
        'name' => 'nome',
        'phone' => 'telefone',
        'price' => 'preço',
    ],
];
```

Add the same keys to `lang/en/validation.php` in English. Laravel's English file ships an empty `attributes` array, and an English visitor would otherwise see keys.

The controller loads the two groups this page needs. Loading `validation` per page, not in the middleware, keeps other pages light:

```php
<?php

namespace App\Http\Controllers;

use App\Http\Requests\StoreCheckoutRequest;
use Illuminate\Http\RedirectResponse;
use Inertia\Inertia;
use Inertia\Response;

class CheckoutController extends Controller
{
    public function create(): Response
    {
        syncLangFiles(['validation', 'checkout']);

        return Inertia::render('Checkout/Create', [
            'order' => [
                'totalInCents' => 123450,
                'placedAt' => now()->toIso8601String(),
            ],
        ]);
    }

    public function store(StoreCheckoutRequest $request): RedirectResponse
    {
        // Create the order from $request->validated().

        return to_route('checkout.create');
    }
}
```

```php
use App\Http\Controllers\CheckoutController;

Route::get('/checkout', [CheckoutController::class, 'create'])->name('checkout.create');
Route::post('/checkout', [CheckoutController::class, 'store'])->name('checkout.store');
```

A real shop would load the order from the cart. A fixed one keeps the example short. Now the page, `resources/js/pages/Checkout/Create.tsx`:

```tsx
import { useForm, usePage } from '@inertiajs/react';
import { reactLang } from '@erag/lang-sync-inertia/react';
import type { FormEvent } from 'react';

type Props = {
    order: { totalInCents: number; placedAt: string };
};

export default function CheckoutCreate({ order }: Props) {
    const { __, trans } = reactLang();
    const { intlLocale } = usePage<{ intlLocale: string }>().props;

    const form = useForm({ name: '', email: '', phone: '', cpf: '' });

    const fields = [
        { name: 'name', type: 'text', label: __('validation.attributes.name') },
        { name: 'email', type: 'email', label: __('validation.attributes.email') },
        { name: 'phone', type: 'tel', label: __('validation.attributes.phone') },
        { name: 'cpf', type: 'text', label: __('checkout.cpf.label') },
    ] as const;

    const money = new Intl.NumberFormat(intlLocale, { style: 'currency', currency: 'BRL' });
    const day = new Intl.DateTimeFormat(intlLocale, { dateStyle: 'short', timeZone: 'America/Sao_Paulo' });

    const cpfDigits = form.data.cpf.replace(/\D/g, '').length;
    const cpfHint = cpfDigits > 0 && cpfDigits !== 11
        ? trans('validation.digits', { attribute: __('checkout.cpf.label'), digits: 11 })
        : '';

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/checkout');
    }

    return (
        <form onSubmit={submit} className="mx-auto max-w-md space-y-5">
            <dl className="flex justify-between rounded-md bg-gray-50 p-4 text-sm">
                <div>
                    <dt className="text-gray-500 first-letter:uppercase">{__('validation.attributes.date')}</dt>
                    <dd>{day.format(new Date(order.placedAt))}</dd>
                </div>
                <div className="text-right">
                    <dt className="text-gray-500 first-letter:uppercase">{__('validation.attributes.price')}</dt>
                    <dd className="text-lg font-semibold">{money.format(order.totalInCents / 100)}</dd>
                </div>
            </dl>

            {fields.map((field) => (
                <div key={field.name}>
                    <label htmlFor={field.name} className="block text-sm font-medium first-letter:uppercase">
                        {field.label}
                    </label>
                    <input
                        id={field.name}
                        type={field.type}
                        inputMode={field.name === 'cpf' ? 'numeric' : undefined}
                        value={form.data[field.name]}
                        onChange={(event) => form.setData(field.name, event.target.value)}
                        className="mt-1 w-full rounded-md border px-3 py-2"
                    />
                    {field.name === 'cpf' && cpfHint && !form.errors.cpf && (
                        <p className="mt-1 text-sm text-amber-700">{cpfHint}</p>
                    )}
                    {form.errors[field.name] && (
                        <p className="mt-1 text-sm text-red-600">{form.errors[field.name]}</p>
                    )}
                </div>
            ))}

            <div className="flex gap-3">
                <button type="submit" disabled={form.processing} className="rounded-md bg-gray-900 px-4 py-2 text-white">
                    {__('actions.submit')}
                </button>
                <button type="button" onClick={() => form.reset()} className="rounded-md border px-4 py-2">
                    {__('actions.cancel')}
                </button>
            </div>
        </form>
    );
}
```

What the customer sees, and where each piece comes from:

- **Labels** use the keys you'd use in PHP, like `__('validation.attributes.phone')`. The label says "Telefone" and a missing value says "É obrigatória a indicação de um valor para o campo telefone." One file, so they always agree.
- **Server errors** arrive in `form.errors` already in Portuguese, including your CPF lines. React only prints them.
- **The CPF hint** shows while the customer types. `trans()` fills the `:attribute` and `:digits` placeholders of the pt_BR `digits` line: "O campo CPF deve conter 11 dígitos." It's the same line Laravel uses for its `digits` rule, so you didn't write a second copy.
- **Buttons** read "Enviar" and "Cancelar" from `lang/pt_BR/actions.php`.

### Format R$ prices and dd/mm/aaaa dates

Brazilians write dates as dd/mm/aaaa and money as R$ with a comma for cents. `Intl` does both when you pass `intlLocale`:

```ts
new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' }).format(1234.5);
// R$ 1.234,50

new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeZone: 'America/Sao_Paulo' })
    .format(new Date('2026-10-25T14:30:00Z'));
// 25/10/2026
```

Keep money in cents in the database and divide only for display. Pass the time zone too, so an order placed late at night shows the Brazilian date.

On the server, for emails and PDFs, `Number::currency(1234.5, in: 'BRL', locale: 'pt_BR')` prints the same `R$ 1.234,50`, and Carbon's `isoFormat('L')` prints `25/10/2026`. PHP takes the underscore form. Format each value in one place, server or browser, so the two never disagree.

**Using React, Vue or Svelte?** The same `syncLangFiles()` call feeds `reactLang()`, `vueLang()` and `svelteLang()`. Install Laravel Lang Sync Inertia with `composer require erag/laravel-lang-sync-inertia` and `npm install @erag/lang-sync-inertia`, then see the [React setup guide](https://erag.in/laravel-lang-sync-inertia/react.html).

## Add a pt_BR and English language switcher in React

The middleware already reads `locale` from the session. Store it with a small route:

```php
use App\Http\Middleware\SetLocale;
use Illuminate\Http\Request;
use Illuminate\Validation\Rule;

Route::post('/locale', function (Request $request) {
    $request->session()->put('locale', $request->validate([
        'locale' => ['required', Rule::in(SetLocale::SUPPORTED)],
    ])['locale']);

    return back();
})->name('locale.update');
```

The switcher posts Laravel's code and labels each language with `Intl`, which needs the hyphen form:

```tsx
import { router, usePage } from '@inertiajs/react';

const languages = ['pt_BR', 'en'];

export default function LanguageSwitcher() {
    const { locale } = usePage<{ locale: string }>().props;

    return (
        <div className="flex gap-2">
            {languages.map((code) => {
                const tag = code.replace('_', '-');

                return (
                    <button
                        key={code}
                        type="button"
                        onClick={() => router.post('/locale', { locale: code }, { preserveScroll: true })}
                        className={`rounded px-2 py-1 text-sm first-letter:uppercase ${locale === code ? 'font-semibold underline' : ''}`}
                    >
                        {new Intl.DisplayNames([tag], { type: 'language' }).of(tag)}
                    </button>
                );
            })}
        </div>
    );
}
```

The buttons read "Português (Brasil)" and "English", each in its own language, with no extra translation file. After the post, Inertia redirects back, the middleware syncs the other folder, and every `__()` call in the page renders the new language. The [React starter kit translation guide](./laravel-starter-kit-react-translations.md) shows how to save the choice on the user's profile.

## Export pt_BR translations to JSON with erag:generate-lang

If you want static JSON files, for a build step or other frontend tooling, export your PHP groups:

```bash
php artisan erag:generate-lang
```

The command writes one JSON file per group to the `output_lang` path in `config/inertia-lang.php`. Folder names keep the underscore, so you get `resources/js/lang/pt_BR/checkout.json`:

```json
{
    "cpf": {
        "label": "CPF",
        "format": "O formato de :attribute não é válido.",
        "invalid": "O campo :attribute é inválido."
    }
}
```

Accents stay readable, so "não" is not turned into an escape code, and the file is easy to review in a pull request.

The package also merges the exported files for the active locale into the `lang` prop of every Inertia response. Groups you load with `syncLangFiles()` win over the export, so page-specific data always comes from your PHP files. Re-run the command after each change to `lang`, for example in your deploy script.

## Test pt_BR messages with Pest

These tests prove Brazilian customers get Brazilian messages, from validation, your own CPF file and the login form:

```bash
php artisan make:test --pest BrazilianCheckoutTest
```

```php
<?php

use App\Models\User;
use Inertia\Testing\AssertableInertia as Assert;

it('rejects an invalid CPF in Brazilian Portuguese', function () {
    $this->withSession(['locale' => 'pt_BR'])
        ->post('/checkout', [
            'name' => fake()->name(),
            'email' => fake()->safeEmail(),
            'phone' => '11987654321',
            'cpf' => '123.456.789-00',
        ])
        ->assertSessionHasErrors(['cpf' => 'O campo CPF é inválido.']);
});

it('asks for the e-mail in Brazilian Portuguese', function () {
    $this->withSession(['locale' => 'pt_BR'])
        ->post('/checkout', [])
        ->assertSessionHasErrors([
            'email' => 'É obrigatória a indicação de um valor para o campo e-mail.',
        ]);
});

it('accepts a valid CPF', function () {
    $this->withSession(['locale' => 'pt_BR'])
        ->post('/checkout', [
            'name' => fake()->name(),
            'email' => fake()->safeEmail(),
            'phone' => '11987654321',
            'cpf' => fake('pt_BR')->cpf(),
        ])
        ->assertSessionDoesntHaveErrors();
});

it('shows the login error in Brazilian Portuguese', function () {
    $user = User::factory()->create();

    $this->withSession(['locale' => 'pt_BR'])
        ->post(route('login.store'), ['email' => $user->email, 'password' => 'wrong-password'])
        ->assertSessionHasErrors([
            'email' => 'As credenciais indicadas não coincidem com as registradas no sistema.',
        ]);
});

it('shares the pt_BR groups with React', function () {
    $this->withSession(['locale' => 'pt_BR'])
        ->get('/checkout')
        ->assertInertia(fn (Assert $page) => $page
            ->component('Checkout/Create')
            ->where('intlLocale', 'pt-BR')
            ->where('lang.checkout.cpf.invalid', 'O campo :attribute é inválido.')
            ->where('lang.actions.submit', 'Enviar'));
});
```

```bash
php artisan test --compact tests/Feature/BrazilianCheckoutTest.php
```

`fake('pt_BR')->cpf()` generates a valid, formatted CPF on every run. The login test assumes a starter kit, where Fortify handles `route('login.store')` and reads the `auth.failed` line from `lang/pt_BR/auth.php`.

## Common problems and fixes

### React shows keys like `checkout.cpf.label` after switching to Portuguese

The locale is `pt-BR` or `pt-br` somewhere, so `syncLangFiles()` looked for a folder that doesn't exist. Use `pt_BR` in `.env`, in `SetLocale::SUPPORTED`, in the session value and in the folder name.

### "RangeError: Incorrect locale information provided"

You passed `pt_BR` to `Intl`. Use the shared `intlLocale` prop, or `code.replace('_', '-')`, whenever you call `Intl.NumberFormat`, `Intl.DateTimeFormat` or `Intl.DisplayNames`.

### The space after "R$" breaks a string comparison

`Intl` and `Number::currency()` put a non-breaking space (U+00A0) between `R$` and the amount, not a normal space. In PHP, compare with `"R$\u{00A0}1.234,50"`, or strip the character before comparing.

### A Brazilian date is off by one day

`new Date('2026-10-25')` means midnight UTC, which is still the 24th in São Paulo. The other way round, an order placed at 22:00 in Brazil is already the next day in UTC. For date-only values, format with `timeZone: 'UTC'`. For real timestamps, pass `'America/Sao_Paulo'` as in the checkout page.

### A CPF typed with dots and a dash fails validation

You added `digits:11` or `numeric` to the `cpf` field. Those rules accept plain digits only, so "123.456.789-09", the way most Brazilians type a CPF, fails before the `Cpf` rule runs. Remove them: the `Cpf` rule already accepts both forms. If you want to store digits only, strip the punctuation in the form request's `prepareForValidation()`.

### The CPF error shows `checkout.cpf.invalid`

You forgot `->translate()` after `$fail()`, so Laravel returned the key as the message. Or the current locale has no `checkout.php`. Every group you use needs a file in every supported folder.

### Customers in Brazil see "palavra-passe" or "utilizador"

Your app is reading the Portugal folder, `lang/pt`. Switch the locale to `pt_BR` and make sure `lang/pt_BR` has the same groups.

### Customers in Portugal get the Brazilian text

This happens when you pick the language from the browser with `getPreferredLanguage(['pt_BR', 'pt', 'en'])`. A `pt-PT` header has no exact match, so Symfony tries plain `pt` and returns the first supported code that starts with it, which is `pt_BR`. List `pt` first: `['pt', 'pt_BR', 'en']`. Brazilian browsers still get `pt_BR`, because the full `pt_BR` match is checked before plain `pt`.

## Frequently asked questions

### Where do I write `pt_BR` and where `pt-BR`?

Write `pt_BR` on the Laravel side: `APP_LOCALE`, folder names, session values and `SetLocale::SUPPORTED`. `syncLangFiles()` uses the locale as a folder name, so the spelling must match exactly. Write `pt-BR` only in the browser, for `Intl` and the `<html lang>` attribute. The shared `intlLocale` prop does that conversion in one place.

### Can one app serve customers in Brazil and in Portugal?

Yes. Keep complete `lang/pt_BR` and `lang/pt` folders with the same groups, add both codes to `SetLocale::SUPPORTED`, and write your own groups twice as well. Vocabulary is the usual difference: a Brazilian form asks for a "celular", a Portuguese one for a "telemóvel". Format money per market too, `BRL` with `pt-BR` and `EUR` with `pt-PT`, where the euro sign goes after the amount.

### Which pt_BR groups does the React checkout page load?

Two calls cover it. The middleware syncs `actions` for every page, and `CheckoutController::create()` adds `syncLangFiles(['validation', 'checkout'])` for the form. Errors from a failed submit already arrive in Portuguese in `form.errors`, so those groups are only for labels, the CPF hint and the buttons. The [validation errors guide](./laravel-lang-sync-validation-errors.md) has more patterns.

### Are Fortify login errors translated to pt_BR?

Yes, as long as `lang/pt_BR/auth.php` exists. Fortify reads `auth.failed` and `auth.throttle` on the server, so a wrong password returns "As credenciais indicadas não coincidem com as registradas no sistema." in `form.errors.email`. See the [auth messages translation guide](./laravel-auth-messages-translation.md) for the full sign-in flow.

### Where should custom messages like CPF live?

In your own group file, such as `lang/pt_BR/checkout.php`, with the same keys in `lang/en/checkout.php`. Use them in a rule with `$fail('checkout.cpf.invalid')->translate()` and in React with `__('checkout.cpf.invalid')` after `syncLangFiles('checkout')`.

### Does transChoice() agree with Laravel on Brazilian plurals?

Yes. Laravel's `trans_choice()` uses the first form only for 1 in `pt_BR`, and the frontend `transChoice()` does the same for a two-form line with no conditions, so `':count item|:count itens'` gives "0 itens", "1 item" and "2 itens" on both sides. Don't mix in the browser's `Intl.PluralRules('pt-BR')`, though: it follows CLDR, which counts 0 as "one" in Brazilian Portuguese. Many Brazilian interfaces skip the question with a zero sentence: `'{0} Nenhum item|{1} :count item|[2,*] :count itens'`.

### Does erag:generate-lang keep accents like "não" and "preço"?

Yes. The command writes JSON with `JSON_UNESCAPED_UNICODE`, so `resources/js/lang/pt_BR/checkout.json` shows "não" as written, not as `n\u00e3o`. The export is optional: `syncLangFiles()` already sends the PHP groups to React through Inertia props, so there's still one source.

## Install Laravel Lang Sync Inertia

Your pt_BR files already work in PHP. Three commands make them work in every Inertia React, Vue or Svelte page:

```bash
composer require erag/laravel-lang-sync-inertia
npm install @erag/lang-sync-inertia
php artisan erag:install-lang
```

- [Laravel Lang Sync Inertia documentation](https://erag.in/laravel-lang-sync-inertia/)
- [Laravel Lang Sync Inertia on GitHub](https://github.com/eramitgupta/laravel-lang-sync-inertia)
- [erag/laravel-lang-sync-inertia on Packagist](https://packagist.org/packages/erag/laravel-lang-sync-inertia)
- [Laravel Lang in Inertia Vue and React: the complete guide](./laravel-lang-inertia-vue-react.md)

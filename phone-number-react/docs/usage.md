---
title: "Using usePhoneNumber in a React Component"
description: "Wire usePhoneNumber to a controlled select and input in React: pass localPhone as value, handleInput as onChange, then set a default country or number."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/usage.md
</div>

# Basic Usage in React

In React the phone field is a controlled input. `usePhoneNumber` owns the state, `phone.localPhone` goes into the input's `value` prop, and `phone.handleInput` goes into its `onChange`. When the hook updates its state, React re-renders the component and the input shows the cleaned digits.

If you have not added the package yet, see [installation](./installation.html) first.

## Minimal example

```tsx
import { usePhoneNumber } from '@erag/phone-number-react'

export function PhoneInput() {
  const phone = usePhoneNumber()

  return (
    <div>
      {/* Country selector */}
      <select
        value={phone.selectedCountry?.isoCode2 ?? ''}
        onChange={(e) =>
          phone.handleInput(
            phone.countryOptions.find(
              (c) => (c.isoCode2 ?? c.key) === e.target.value
            ) ?? ''
          )
        }
      >
        {phone.countryOptions.map((country) => (
          <option key={country.key} value={country.isoCode2 ?? country.key}>
            {country.isoCode2} — {country.name}
          </option>
        ))}
      </select>

      {/* Phone input */}
      <input
        value={phone.localPhone}
        onChange={phone.handleInput}
        inputMode="numeric"
        placeholder={phone.mask}
        autoCorrect="off"
        autoCapitalize="off"
        spellCheck={false}
      />

      {/* Helpers */}
      <p>Calling code: {phone.callingCode}</p>
      <p>Mask: {phone.mask}</p>
      <p>{phone.isValid ? 'Valid phone number' : 'Enter a valid phone number'}</p>
    </div>
  )
}
```

## How `handleInput` works

`handleInput` is the one handler for both fields. It accepts:

- A `ChangeEvent<HTMLInputElement>` from the phone input's `onChange`
- A plain `string`
- A `PhoneCountry` object, which switches the selected country

For an event or a string, it removes non-digits, removes a leading calling code, cuts the digits to the country's maximum length, stores the result in state and returns `true` if the new value has a valid length. For an event it also writes the cleaned digits back to `event.target.value`.

You can call it with a string yourself, for example to apply a pasted value:

```ts
phone.handleInput('+91 98765-43210') // localPhone becomes '9876543210' on the next render
```

### Reading the new value in the same handler

React applies state updates on the next render, so `phone.localPhone` and `phone.isValid` still hold the old values right after you call `handleInput`. Inside the same handler, use the boolean that `handleInput` returns, or read `event.target.value`, which already holds the cleaned digits:

```tsx
function onPhoneChange(e: React.ChangeEvent<HTMLInputElement>) {
  const isNowValid = phone.handleInput(e)
  const cleanedDigits = e.target.value

  console.log(cleanedDigits, isNowValid)
}
```

When you pass a country object, the returned boolean is worked out before the new country takes effect. Read `phone.isValid` on the next render instead.

## Handling the country select

The select's `value` is the selected ISO code. On change, look up the matching `PhoneCountry` in `countryOptions` and pass the whole object to `handleInput`:

```tsx
<select
  value={phone.selectedCountry?.isoCode2 ?? ''}
  onChange={(e) =>
    phone.handleInput(
      phone.countryOptions.find(
        (c) => (c.isoCode2 ?? c.key) === e.target.value
      ) ?? ''
    )
  }
>
```

Changing the country also re-cuts the current digits to the new country's maximum length.

## Default country

The hook starts with India (`IN`). Pass `countryCode` to start somewhere else:

```ts
const phone = usePhoneNumber({ countryCode: 'GB' })
```

## Pre-fill a phone number

Pass `phone` to start with a value, for example when editing a saved profile:

```ts
const phone = usePhoneNumber({ countryCode: 'IN', phone: '9876543210' })
```

The value is cleaned and cut to the country's maximum length. Both `countryCode` and `phone` are used only for the first render, because they seed `useState`. Changing them later does not reset the field; give the component a new `key` if you need to start over.

## Next steps

The [examples page](./examples.html) shows complete forms, including one with Inertia. To load your own country list, read [custom data](./custom-data.html). Every option and return value is listed in the [API reference](./api.html).

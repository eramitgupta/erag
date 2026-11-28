---
title: "usePhoneNumber Hook API for React"
description: "Reference for the React usePhoneNumber hook: the options argument, each plain return value, and how handleInput treats events, strings and countries."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/api.md
</div>

# React Hook API Reference

`usePhoneNumber` from `@erag/phone-number-react` takes one optional options object and returns plain values plus one handler. None of the returned values is a ref or an observable. Each render gives you a new object, and you read `phone.localPhone` or `phone.isValid` straight in your JSX.

For a walkthrough instead of a reference, see [basic usage](./usage.html).

## `usePhoneNumber(options?)`

```ts
import { usePhoneNumber } from '@erag/phone-number-react'

function usePhoneNumber(options?: PhoneNumberOptions): PhoneNumberHelpers
```

### Parameters

| Parameter | Type | Default | Description |
| --------- | ---- | ------- | ----------- |
| `options` | `PhoneNumberOptions` | `phoneNumberData` | Optional. Country data, the starting country, and a starting phone value. |

### Options shape

```ts
interface PhoneNumberOptions {
  countries?: PhoneCountry[]    // Country list; the bundled list is used when missing
  dialCodes?: PhoneDialCode[]   // Dial-code list
  countryCode?: string          // Starting country, for example 'IN'
  phone?: string                // Starting phone value
}
```

How the hook reads each option:

- `countries` is read on every render, so a new array from state is picked up on the next render. See [custom data](./custom-data.html).
- `countryCode` and `phone` seed `useState` and are only used on the first render.
- `dialCodes` is part of the accepted shape, but none of the returned values are computed from it.

---

## Return values

### `countryOptions`

```ts
countryOptions: PhoneCountry[]
```

The country list to render in a `<select>` or a custom dropdown. It is the `countries` array you passed, or the bundled list.

---

### `selectedCountry`

```ts
selectedCountry: PhoneCountry | undefined
```

The selected country record, or `undefined` when no record matches the current key. Use `selectedCountry?.isoCode2` as the `value` of a controlled `<select>`.

---

### `localPhone`

```ts
localPhone: string
```

The cleaned local digits: non-digits removed, a leading calling code removed, and cut to the country's maximum length. Use it as the controlled `value` of your phone `<input>`.

---

### `callingCode`

```ts
callingCode: string | null
```

The first entry of the selected country's `countryCodes`, with a `+` in front, for example `+91` for India. It is `null` when the country is not found or has no codes.

---

### `mask`

```ts
mask: string
```

A pattern where `#` stands for a digit, for example `+91 ##### #####` for India or `+44 ##### #####` for the United Kingdom. It is built from metadata bundled in the package, keyed by the country's ISO2 code. Use it as a `placeholder` or a hint. The hook does not apply it to the input.

---

### `isValid`

```ts
isValid: boolean
```

`true` when `localPhone` is not empty and its length is one of the selected country's allowed lengths. `false` otherwise.

---

### `handleInput`

```ts
handleInput: (value: PhoneInputValue) => boolean
```

The handler for both the phone input and the country select.

| Input type | Behavior |
| ---------- | -------- |
| `ChangeEvent<HTMLInputElement>` | Reads `event.target.value`, cleans and cuts it, stores it, and writes the cleaned digits back to `event.target.value` |
| `string` | Cleans and cuts the string and stores it |
| `PhoneCountry` object | Switches the selected country and re-cuts the current digits for it |

**Returns:** `boolean`. For an event or a string, it is the validity of the new digits. For a country object, it is worked out before the switch, so read `isValid` on the next render.

On the phone input:

```tsx
<input value={phone.localPhone} onChange={phone.handleInput} />
```

On the country select:

```tsx
onChange={(e) =>
  phone.handleInput(
    phone.countryOptions.find((c) => (c.isoCode2 ?? c.key) === e.target.value) ?? ''
  )
}
```

---

## Allowed lengths and maximum length

The allowed lengths come from the first of these fields that is set on the country record: `phone_lengths`, `phoneLengths`, `phone_length`, `phoneLength`, `phone_max_length`, `phoneMaxLength`. If none is set, the bundled metadata for the country's ISO2 code is used. The bundled country records do not set any of these fields, so with the default data every length comes from that metadata.

The maximum length is the largest allowed length. If a country has no lengths at all, input is capped at 15 digits minus the calling code digits, and `isValid` stays `false`.

---

## Exported data

```ts
import {
  countries,        // PhoneCountry[], 246 records
  dialCodes,        // PhoneDialCode[], 574 records
  phoneNumberData,  // { countries, dialCodes }
} from '@erag/phone-number-react'
```

The types behind every signature on this page are described on the [TypeScript types page](./types.html). For full components, see the [examples](./examples.html).

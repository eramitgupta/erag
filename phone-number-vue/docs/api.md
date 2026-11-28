---
title: "usePhoneNumber Composable API for Vue 3"
description: "Reference for the Vue 3 usePhoneNumber composable: a plain or Ref argument, the Ref and ComputedRef return values, and what handleInput accepts."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/api.md
</div>

# Vue Composable API Reference

`usePhoneNumber` in `@erag/phone-number-vue` accepts a plain options object or a `Ref` that holds one, and returns refs. In `<script setup>` you read them with `.value`. In the template, destructured refs are unwrapped for you, so `{{ callingCode }}` prints the string.

For a step-by-step guide rather than a reference, see [basic usage](./usage.html).

## `usePhoneNumber(source?)`

```ts
import { usePhoneNumber } from '@erag/phone-number-vue'

function usePhoneNumber(
  source?: PhoneNumberOptions | Ref<PhoneNumberOptions | undefined>
): PhoneNumberHelpers
```

### Parameters

| Parameter | Type | Default | Description |
| --------- | ---- | ------- | ----------- |
| `source` | `PhoneNumberOptions \| Ref<PhoneNumberOptions \| undefined>` | `phoneNumberData` | Optional. A plain object or a `Ref` with country data, the starting country and a starting phone value. |

### Options shape

```ts
interface PhoneNumberOptions {
  countries?: PhoneCountry[]    // Country list; the bundled list is used when missing
  dialCodes?: PhoneDialCode[]   // Dial-code list
  countryCode?: string          // Starting country, for example 'IN'
  phone?: string                // Starting phone value
}
```

How each option is read:

- `countries` is read inside a `computed`, through `unref`. When you pass a `Ref` and assign it new data, the list and every value built on it update. See [custom data](./custom-data.html).
- `countryCode` and `phone` are read once, when `usePhoneNumber` is called.
- `dialCodes` is part of the accepted shape, but none of the returned refs are computed from it.

---

## Returned refs

### `countryOptions`

```ts
countryOptions: ComputedRef<PhoneCountry[]>
```

The country list for a `<select>` or custom dropdown: your `countries`, or the bundled list.

---

### `selectedCountry`

```ts
selectedCountry: WritableComputedRef<PhoneCountry | undefined>
```

The selected country record, or `undefined` when no record matches. Bind it with `v-model` on a `<select>` whose options use the full country object as `:value`.

Setting it changes the country key, re-cuts `localPhone` for the new country, and so updates `callingCode`, `mask` and `isValid`.

---

### `localPhone`

```ts
localPhone: Ref<string>
```

The cleaned local digits: non-digits removed, a leading calling code removed, and cut to the country's maximum length. Bind it with `v-model` on the phone input, together with `@input="handleInput"`.

---

### `callingCode`

```ts
callingCode: ComputedRef<string | null>
```

The first entry of the selected country's `countryCodes` with a `+` in front, for example `+91` for India. `null` when the country is not found or has no codes.

---

### `mask`

```ts
mask: ComputedRef<string>
```

A pattern where `#` is one digit, for example `+91 ##### #####` for India or `+61 ### ### ###` for Australia. It comes from length and grouping metadata bundled in the package, looked up by ISO2 code. It is meant for a placeholder or hint and is not applied to the input.

---

### `isValid`

```ts
isValid: ComputedRef<boolean>
```

`true` when `localPhone` is not empty and its length is one of the selected country's allowed lengths. Useful for `:disabled` on a submit button or in a `watch`.

---

### `handleInput`

```ts
handleInput: (value: PhoneInputValue) => boolean
```

The handler for the phone text field. Pass it to `@input`.

| Input type | Behavior |
| ---------- | -------- |
| Native input `Event` | Reads `event.target.value`, cleans and cuts it, sets `localPhone`, and writes the cleaned digits back to the element |
| `string` | Cleans and cuts the string and sets `localPhone` |
| `PhoneCountry` object | Not a country switch. The object is read as text, so the digits are cleared. Use `selectedCountry` to change the country. |

**Returns:** `boolean`, the validity of the new digits. `localPhone.value` is already updated when it returns.

---

## Allowed lengths and maximum length

A country's allowed lengths come from the first of these fields that is set: `phone_lengths`, `phoneLengths`, `phone_length`, `phoneLength`, `phone_max_length`, `phoneMaxLength`. When none is set, the bundled metadata for the ISO2 code is used. The bundled country records set none of these fields, so with the default data the lengths always come from that metadata.

The maximum length is the largest allowed length. A country with no lengths at all is capped at 15 digits minus its calling code digits, and `isValid` stays `false` for it.

---

## Exported data

```ts
import {
  countries,        // PhoneCountry[], 246 records
  dialCodes,        // PhoneDialCode[], 574 records
  phoneNumberData,  // { countries, dialCodes }
} from '@erag/phone-number-vue'
```

The ref types used above are spelled out on the [TypeScript types page](./types.html). For complete components, see the [examples](./examples.html).

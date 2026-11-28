---
title: "TypeScript Types for Phone Number React"
description: "TypeScript types exported by @erag/phone-number-react, such as PhoneCountry, PhoneNumberOptions and PhoneNumberHelpers, whose fields are plain values."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/types.md
</div>

# TypeScript Types in Phone Number React

Every type the React hook uses is exported from `@erag/phone-number-react`, so you can type component props, state and helper functions with the same names the hook uses. The return type, `PhoneNumberHelpers`, holds plain values such as `string`, `boolean` and `PhoneCountry[]`, which is how React state reaches JSX.

The [API reference](./api.html) explains what each field does at runtime. This page lists the shapes.

## Import types

```ts
import type {
  PhoneCountry,
  PhoneDialCode,
  PhoneNumberSharedData,
  PhoneNumberOptions,
  PhoneNumberHelpers,
  PhoneInputValue,
  PhoneNumberCountryKey,
  PhoneCountryMetadata,
} from '@erag/phone-number-react'
```

## Typing a child component

Because `PhoneNumberHelpers` is a plain object, you can pass the whole hook result to a child component as a prop and type it directly:

```tsx
import { usePhoneNumber, type PhoneNumberHelpers } from '@erag/phone-number-react'

function PhoneHint({ phone }: { phone: PhoneNumberHelpers }) {
  return <small>{phone.isValid ? 'Looks good' : `Format: ${phone.mask}`}</small>
}

export function ContactForm() {
  const phone = usePhoneNumber({ countryCode: 'GB' })

  return (
    <>
      <input value={phone.localPhone} onChange={phone.handleInput} />
      <PhoneHint phone={phone} />
    </>
  )
}
```

---

## `PhoneCountry`

One country record. Both snake_case and camelCase length fields are accepted.

```ts
interface PhoneCountry {
  name: string
  key: string
  countryCodes?: string[]
  isoCode2?: string
  isoCode3?: string
  iso2?: string
  iso3?: string
  flag?: string
  flag_url?: string
  phone_length?: number
  phone_lengths?: number[]
  phone_max_length?: number
  phoneLength?: number
  phoneLengths?: number[]
  phoneMaxLength?: number
  [key: string]: unknown     // allows extra fields
}
```

How these fields are used when you supply your own records is covered in [custom data](./custom-data.html).

---

## `PhoneDialCode`

One dial-code record.

```ts
interface PhoneDialCode {
  label?: string
  value?: string
  country?: string
  country_code?: string
  dial_code?: string
  countryCodes?: string[]
  isoCode2?: string
  isoCode3?: string
  [key: string]: unknown
}
```

---

## `PhoneNumberSharedData`

The data part of the hook's argument.

```ts
interface PhoneNumberSharedData {
  countries?: PhoneCountry[]
  dialCodes?: PhoneDialCode[]
}
```

---

## `PhoneNumberOptions`

`PhoneNumberSharedData` plus the starting state.

```ts
interface PhoneNumberOptions extends PhoneNumberSharedData {
  countryCode?: string   // Starting country code, for example 'IN'
  phone?: string         // Starting phone value
}
```

---

## `PhoneNumberHelpers`

What `usePhoneNumber` returns in the React package:

```ts
interface PhoneNumberHelpers {
  countryOptions: PhoneCountry[]
  selectedCountry: PhoneCountry | undefined
  mask: string
  callingCode: string | null
  localPhone: string
  isValid: boolean
  handleInput: (value: PhoneInputValue) => boolean
}
```

---

## `PhoneInputValue`

The union accepted by `handleInput`.

```ts
type PhoneInputValue = string | PhoneCountry | { target?: unknown }
```

A plain string, a country object (which switches the country in the React hook), or an event-like object with a `target`, such as a React `ChangeEvent`.

---

## `PhoneNumberCountryKey`

A loose key type used for country lookups.

```ts
type PhoneNumberCountryKey = string | number | null | undefined
```

---

## `PhoneCountryMetadata`

The shape of one entry in the bundled length and grouping metadata. `lengths` are the allowed digit counts and `groups` are the digit group sizes used to build `mask`.

```ts
type PhoneCountryMetadata = {
  lengths: number[]
  groups: number[]
}
```

If you are unsure whether the types are set up in your project, see [installation](./installation.html).

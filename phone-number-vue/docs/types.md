---
title: "TypeScript Types for Phone Number Vue"
description: "TypeScript types exported by @erag/phone-number-vue, including PhoneNumberHelpers, whose fields are Vue Ref, ComputedRef and WritableComputedRef values."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/types.md
</div>

# TypeScript Types in Phone Number Vue

The return type of the Vue composable, `PhoneNumberHelpers`, is made of Vue's own reactivity types: `Ref<string>` for `localPhone`, `WritableComputedRef` for `selectedCountry`, and `ComputedRef` for everything else. They are imported from `vue`, so they line up with the refs and computed values in the rest of your components. The data types for countries and dial codes are exported from `@erag/phone-number-vue` as well.

What each field does at runtime is explained in the [API reference](./api.html).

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
} from '@erag/phone-number-vue'
```

## Typing your own composable

A common pattern is to wrap `usePhoneNumber` in a project composable that adds a computed full number. The types carry through:

```ts
import { computed } from 'vue'
import { usePhoneNumber, type PhoneNumberOptions } from '@erag/phone-number-vue'

export function useFullPhone(options?: PhoneNumberOptions) {
  const phone = usePhoneNumber(options)

  const fullPhone = computed(() =>
    phone.callingCode.value && phone.localPhone.value
      ? `${phone.callingCode.value}${phone.localPhone.value}`
      : ''
  )

  return { ...phone, fullPhone }
}
```

Inside a composable you read the refs with `.value`. When a component destructures the result in `<script setup>`, the template unwraps them.

---

## `PhoneNumberHelpers`

What `usePhoneNumber` returns in the Vue package:

```ts
interface PhoneNumberHelpers {
  countryOptions: ComputedRef<PhoneCountry[]>
  selectedCountry: WritableComputedRef<PhoneCountry | undefined>
  mask: ComputedRef<string>
  callingCode: ComputedRef<string | null>
  localPhone: Ref<string>
  isValid: ComputedRef<boolean>
  handleInput: (value: PhoneInputValue) => boolean
}
```

---

## `PhoneCountry`

One country record. Both snake_case and camelCase length fields are accepted, so data from different sources can be used as is.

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

Which of these fields the composable reads is covered in [custom data](./custom-data.html).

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

The data part of the composable's argument. Wrap it in `ref<PhoneNumberSharedData>()` when the data arrives later.

```ts
interface PhoneNumberSharedData {
  countries?: PhoneCountry[]
  dialCodes?: PhoneDialCode[]
}
```

---

## `PhoneNumberOptions`

`PhoneNumberSharedData` plus the starting state. The composable accepts it directly or as `Ref<PhoneNumberOptions | undefined>`.

```ts
interface PhoneNumberOptions extends PhoneNumberSharedData {
  countryCode?: string   // Starting country code, for example 'IN'
  phone?: string         // Starting phone value
}
```

---

## `PhoneInputValue`

The union in the `handleInput` signature.

```ts
type PhoneInputValue = string | PhoneCountry | { target?: unknown }
```

In the Vue composable, pass an input event or a string. A `PhoneCountry` fits the type but does not switch the country; set `selectedCountry` for that.

---

## `PhoneNumberCountryKey`

A loose key type used for country lookups.

```ts
type PhoneNumberCountryKey = string | number | null | undefined
```

---

## `PhoneCountryMetadata`

The shape of one entry in the bundled metadata. `lengths` are the allowed digit counts and `groups` are the group sizes that make up `mask`.

```ts
type PhoneCountryMetadata = {
  lengths: number[]
  groups: number[]
}
```

If your editor does not pick up these types, check the setup on the [installation page](./installation.html).

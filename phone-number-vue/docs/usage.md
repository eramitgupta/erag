---
title: "Binding usePhoneNumber with v-model in Vue 3"
description: "Bind the Vue usePhoneNumber composable with v-model: selectedCountry on the select, localPhone with @input handleInput on the field, plus starting options."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/usage.md
</div>

# Basic Usage in Vue 3

In a Vue 3 single-file component you destructure the composable in `<script setup>` and bind its refs in the template. `v-model="selectedCountry"` drives the country select, `v-model="localPhone"` together with `@input="handleInput"` drives the phone field, and `callingCode`, `mask` and `isValid` re-compute whenever either of them changes.

Install the package first if you have not: see [installation](./installation.html).

## Minimal example

```vue
<script setup lang="ts">
import { usePhoneNumber } from '@erag/phone-number-vue'

const {
  selectedCountry,
  countryOptions,
  localPhone,
  callingCode,
  mask,
  isValid,
  handleInput,
} = usePhoneNumber()
</script>

<template>
  <div>
    <!-- Country selector -->
    <select v-model="selectedCountry">
      <option
        v-for="country in countryOptions"
        :key="country.isoCode2 ?? country.key"
        :value="country"
      >
        {{ country.isoCode2 }} — {{ country.name }}
      </option>
    </select>

    <!-- Phone input -->
    <input
      v-model="localPhone"
      @input="handleInput"
      autocorrect="off"
      autocapitalize="off"
      spellcheck="false"
      inputmode="numeric"
      :placeholder="mask"
    />

    <!-- Helpers -->
    <p>Calling code: {{ callingCode }}</p>
    <p>Mask: {{ mask }}</p>
    <p>{{ isValid ? 'Valid phone number' : 'Enter a valid phone number' }}</p>
  </div>
</template>
```

## What `handleInput` does

`v-model` alone would store whatever the user types. `@input="handleInput"` runs on the same event and replaces it with the cleaned value. `handleInput` accepts:

- A native input `Event` (from `@input`)
- A plain `string`

It removes non-digits, removes a leading calling code, cuts the digits to the country's maximum length, sets `localPhone`, writes the cleaned digits back to the input element, and returns `true` if the new value has a valid length.

The update is synchronous. Right after `handleInput` returns, `localPhone.value` and `isValid.value` already hold the new state:

```ts
function onPaste(text: string) {
  handleInput(text)              // e.g. '+91 98765-43210'
  console.log(localPhone.value)  // '9876543210'
  console.log(isValid.value)     // true
}
```

::: warning Country changes go through selectedCountry
In the Vue composable, `handleInput` always treats its argument as phone input. Passing it a country object does not switch the country; it clears the digits. Change the country through `selectedCountry` instead.
:::

## How `selectedCountry` works

`selectedCountry` is a `WritableComputedRef`. Bind it with `v-model` on a `<select>` whose options use the full country object as `:value`:

```vue
<select v-model="selectedCountry">
  <option v-for="c in countryOptions" :key="c.key" :value="c">
    {{ c.isoCode2 }} — {{ c.name }}
  </option>
</select>
```

Setting it updates the internal country key, re-cuts the current digits for the new country, and so updates `callingCode`, `mask` and `isValid`. You can also set it from code:

```ts
selectedCountry.value = countryOptions.value.find((c) => c.isoCode2 === 'GB')
```

## Reacting to changes

The return values are ordinary Vue refs, so `watch` and `computed` work on them:

```ts
import { watch } from 'vue'

watch(isValid, (valid) => {
  console.log(valid ? 'Number looks complete' : 'Number is incomplete')
})
```

## Default country

The composable starts with India (`IN`). Pass `countryCode` to start elsewhere:

```ts
const phone = usePhoneNumber({ countryCode: 'GB' })
```

## Pre-fill a phone number

Pass `phone` to start `localPhone` with a value, for example a saved number:

```ts
const phone = usePhoneNumber({ countryCode: 'IN', phone: '9876543210' })
```

The value is cleaned and cut to the country's maximum length. `countryCode` and `phone` are read once, when `usePhoneNumber` runs.

## Next steps

See complete forms, including one with Inertia, on the [examples page](./examples.html). To use your own country list or a ref filled from an API, read [custom data](./custom-data.html). Every ref and its type is in the [API reference](./api.html).

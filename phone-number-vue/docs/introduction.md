---
title: "What the Vue 3 Phone Number Composable Does"
description: "Overview of @erag/phone-number-vue: the refs and computed values the usePhoneNumber composable returns, when it suits a Vue 3 form, and its limits."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/introduction.md
</div>

# Introduction to Phone Number Vue

`@erag/phone-number-vue` is a Vue 3 composable built on the Composition API. Call `usePhoneNumber()` in `<script setup>` and you get refs back: `localPhone` is a writable `Ref<string>`, `selectedCountry` is a writable computed ref, and `callingCode`, `mask` and `isValid` are computed from those two. Change either one and everything that depends on it updates on its own.

Because `localPhone` and `selectedCountry` are writable, you can bind them with `v-model` in the template. On the phone field you also add `@input="handleInput"`, which cleans each value and cuts it to the selected country's length. The [package home](./) shows a minimal component you can copy.

## What the composable returns

| Name | Vue type | What it holds |
| ---- | -------- | ------------- |
| `selectedCountry` | `WritableComputedRef` | The selected country. It starts as India (`IN`) unless you pass `countryCode`. |
| `localPhone` | `Ref<string>` | The local digits, with non-digits and a leading calling code removed, cut to the country's maximum length. |
| `callingCode` | `ComputedRef` | The calling code, for example `+91`. |
| `mask` | `ComputedRef` | A pattern such as `+91 ##### #####` for India or `+1 (###) ###-####` for Canada. |
| `isValid` | `ComputedRef` | `true` when the digit count matches one of the country's allowed lengths. |
| `countryOptions` | `ComputedRef` | The country list. The bundled list has 246 countries. |
| `handleInput` | function | The input handler for the phone field. |

## When it is a good fit

Use `@erag/phone-number-vue` when:

- Your Vue app already has input and select components, and you want to drive them with `v-model`.
- You want extra digits for the chosen country dropped while the user types, without a masking library.
- You want validation based on the chosen country's lengths, available as a computed you can watch or bind to `:disabled`.
- You want typed refs in TypeScript. Declarations ship with the package.

## When to pick something else

The composable has no template, no styles and no flag images. If you want a finished phone input component, this is not one. The check is length only; it cannot tell whether a number is assigned or reachable.

## In a single-file component

```vue
<script setup lang="ts">
import { usePhoneNumber } from '@erag/phone-number-vue'

const { localPhone, mask, isValid, handleInput } = usePhoneNumber()
</script>

<template>
  <div>
    <input v-model="localPhone" @input="handleInput" :placeholder="mask" />
    <small v-if="localPhone && !isValid">Check the number length</small>
  </div>
</template>
```

Destructuring keeps each ref a top-level binding, so the template unwraps it and you write `localPhone`, not `localPhone.value`.

## Reactive data source

The first argument can be a plain object or a `Ref`. The country list is a `computed` over that argument, so assigning new data to the ref updates `countryOptions` and every value built from it. `countryCode` and `phone` are read once, when `usePhoneNumber` is called. The [custom data page](./custom-data.html) shows this with data loaded in `onMounted`.

## Package details

| Property        | Value                                        |
| --------------- | -------------------------------------------- |
| Package name    | `@erag/phone-number-vue`                     |
| Version         | `1.0.2`                                      |
| Framework       | Vue 3 (`^3.0.0` peer dependency)             |
| Language        | TypeScript                                   |
| Module format   | ESM                                          |
| License         | MIT                                          |
| Repository      | [github.com/eramitgupta/phone-number-vue](https://github.com/eramitgupta/phone-number-vue) |

## Where to go next

[Install the package](./installation.html), then follow [basic usage](./usage.html) to bind it in a form. Each ref is described in the [API reference](./api.html). To report a bug or propose a change, read the [contributing guide](./contributing.html).

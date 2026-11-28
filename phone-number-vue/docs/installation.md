---
title: "Install the Vue 3 Phone Number Composable"
description: "Add @erag/phone-number-vue to a Vue 3 project with npm, yarn or pnpm, check the vue ^3.0.0 peer dependency, and try the composable in a script setup SFC."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/installation.md
</div>

# Installing Phone Number Vue

`@erag/phone-number-vue` has one peer dependency, `vue` at `^3.0.0`, and no runtime dependencies. The composable imports `ref`, `computed` and `unref` from your project's own copy of Vue; the package build keeps `vue` external instead of bundling it.

To find out first whether the composable fits your project, read the [introduction](./introduction.html).

## Install the package

::: code-group

```bash [npm]
npm install @erag/phone-number-vue
```

```bash [yarn]
yarn add @erag/phone-number-vue
```

```bash [pnpm]
pnpm add @erag/phone-number-vue
```

:::

## Requirements

| Requirement | Version  |
| ----------- | -------- |
| Vue          | `^3.0.0` |
| TypeScript   | Optional. Type declarations ship in the package. |

The package is published as an ES module only. Its `exports` field has an `import` entry and no `require` entry.

## Try it in a component

Drop this single-file component into a page. With the bundled data it should print `india +91`, the default country and its calling code (bundled country names are lowercase):

```vue
<script setup lang="ts">
import { usePhoneNumber } from '@erag/phone-number-vue'

const { selectedCountry, callingCode } = usePhoneNumber()
</script>

<template>
  <p>{{ selectedCountry?.name }} {{ callingCode }}</p>
</template>
```

Call `usePhoneNumber` from `<script setup>`, a `setup()` function, or your own composable, the same places you would use `ref` and `computed`.

## What is included

The package exports:

- `usePhoneNumber`, the composable
- `countries`, the bundled country records
- `dialCodes`, the bundled dial-code records
- `phoneNumberData`, an object holding both lists
- TypeScript types, including the Vue ref types of the return value, listed on the [types page](./types.html)

```ts
import {
  usePhoneNumber,
  countries,
  dialCodes,
  phoneNumberData,
} from '@erag/phone-number-vue'
```

## Next step

Continue with [basic usage](./usage.html) to bind the refs with `v-model`, or see the [API reference](./api.html) for every return value. The [Phone Number Vue home page](./) has a short summary of the package.

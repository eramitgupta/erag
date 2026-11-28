---
layout: home
title: "Phone Number Vue: usePhoneNumber Composable for Vue 3 Forms"
titleTemplate: false
description: "usePhoneNumber is a headless Vue 3 composable that returns refs for country, digits, calling code, mask and validity, ready to bind with v-model."
hero:
  name: 'Phone Number Vue'
  text: 'Reactive phone field state for Vue 3'
  tagline: 'usePhoneNumber returns refs for the selected country and the digits, plus a computed calling code, mask and validity flag. Bind them with v-model in your own template.'
  image:
    src: /phone-vue.svg
    alt: Phone Number Vue Logo
  actions:
    - theme: brand
      text: Get Started
      link: /installation.html
    - theme: alt
      text: API Reference
      link: /api.html

features:
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><circle cx="12" cy="12" r="10"></circle><line x1="2" y1="12" x2="22" y2="12"></line><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"></path></svg>'
    title: Reactive Country Selection
    details: 'selectedCountry is a writable computed ref, so v-model on a select switches between the 246 bundled countries.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><line x1="4" y1="9" x2="20" y2="9"></line><line x1="4" y1="15" x2="20" y2="15"></line><line x1="10" y1="3" x2="8" y2="21"></line><line x1="16" y1="3" x2="14" y2="21"></line></svg>'
    title: Digits Cleaned on Input
    details: 'Add @input with handleInput next to v-model, and localPhone keeps only digits, cut to the selected country maximum length.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"></path><polyline points="22 4 12 14.01 9 11.01"></polyline></svg>'
    title: Computed Validity
    details: 'isValid is a ComputedRef that updates whenever the digits or the country change. Bind it to a disabled attribute or watch it.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><rect x="3" y="3" width="18" height="18" rx="2" ry="2"></rect><line x1="3" y1="9" x2="21" y2="9"></line><line x1="9" y1="21" x2="9" y2="9"></line></svg>'
    title: Mask as a Computed Ref
    details: 'mask re-computes for each country, for example +91 ##### ##### for India. Bind it to a placeholder; it is never forced onto the input.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z"></path></svg>'
    title: Calling Code Ref
    details: 'callingCode is a computed string such as +91, or null when no country matches. Join it with localPhone in a computed for submit.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><rect x="4" y="4" width="16" height="16" rx="2" ry="2"></rect><rect x="9" y="9" width="6" height="6"></rect><line x1="9" y1="1" x2="9" y2="4"></line><line x1="15" y1="1" x2="15" y2="4"></line><line x1="9" y1="20" x2="9" y2="23"></line><line x1="15" y1="20" x2="15" y2="23"></line><line x1="20" y1="9" x2="23" y2="9"></line><line x1="20" y1="15" x2="23" y2="15"></line><line x1="1" y1="9" x2="4" y2="9"></line><line x1="1" y1="15" x2="4" y2="15"></line></svg>'
    title: Works With Any Template
    details: 'No components or styles ship with it. Bind the refs to native elements or to inputs from your own Vue UI kit.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><line x1="16.5" y1="9.4" x2="7.5" y2="4.21"></line><polygon points="12 22.08 12 12 3 6.92 3 17.08 12 22.08"></polygon><polygon points="12 12 21 6.92 21 17.08 12 22.08"></polygon><polygon points="12 2 3 6.92 12 12 21 6.92 12 2"></polygon><line x1="12" y1="22.08" x2="12" y2="12"></line></svg>'
    title: Static or Ref Data
    details: 'Use the bundled records, pass your own object, or pass a ref and assign API data to it later. The country list follows the ref.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"></path></svg>'
    title: Typed Vue Refs
    details: 'Declarations use Ref, ComputedRef and WritableComputedRef from vue, so the return values type-check like the refs you write yourself.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/index.md
</div>


<PhonePlayground />

## What Phone Number Vue does

`@erag/phone-number-vue` is a Vue 3 composable, `usePhoneNumber`, for building a phone number field with the Composition API. It returns two writable refs, `selectedCountry` and `localPhone`, and computed refs built from them: `callingCode`, `mask`, `isValid` and `countryOptions`. Because they are ordinary Vue refs, you can bind them with `v-model`, use them in `computed`, or `watch` them. The package ships 246 country records and 574 dial-code records, and its only peer dependency is `vue` `^3.0.0`.

There is no component and no stylesheet. Your template decides how the field looks.

## A minimal single-file component

```vue
<script setup lang="ts">
import { usePhoneNumber } from '@erag/phone-number-vue'

const { selectedCountry, countryOptions, localPhone, callingCode, mask, isValid, handleInput } =
  usePhoneNumber()
</script>

<template>
  <div>
    <select v-model="selectedCountry">
      <option v-for="country in countryOptions" :key="country.key" :value="country">
        {{ country.isoCode2 }} - {{ country.name }}
      </option>
    </select>
    <input v-model="localPhone" @input="handleInput" inputmode="numeric" :placeholder="mask" />
    <small>{{ callingCode }}</small>
    <small>{{ isValid ? 'Valid phone number' : 'Enter a valid phone number' }}</small>
  </div>
</template>
```

`v-model` on the select sets the country, and `@input="handleInput"` on the field cleans each value. With India selected, which allows 10 local digits, an eleventh digit is removed straight away. The [basic usage guide](./usage.html) explains each binding.

## Using it in a Laravel and Inertia form

The package does not depend on Laravel or Inertia. In an Inertia Vue page, keep the phone state in the composable and `watch` `callingCode` and `localPhone` to copy the full number into your `useForm` object. The length check runs only in the browser, so validate the number again in Laravel. The [examples page](./examples.html) has the complete form.

## Where to start

- [Introduction](./introduction.html): the refs the composable returns
- [Installation](./installation.html): npm, yarn and pnpm commands
- [API reference](./api.html): every option and ref
- [Custom data](./custom-data.html): static objects and reactive refs
- [TypeScript types](./types.html): Vue ref types and data shapes
- [Contributing](./contributing.html): issues and pull requests

---
title: "Vue 3 Phone Input Examples with usePhoneNumber"
description: "Vue 3 SFC examples for usePhoneNumber: a computed full number on submit, an Inertia useForm profile form, ref-based API data and a Tailwind styled field."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/examples.md
</div>

# Vue 3 Phone Field Examples

Every example on this page is a Vue 3 single-file component written with `<script setup lang="ts">`. The composable's refs are bound with `v-model`, and where the full international number is needed it is a `computed` or a `watch` over `callingCode` and `localPhone`, so it never falls out of step with the field.

If you are new to the composable, start with [basic usage](./usage.html). Each ref used below is described in the [API reference](./api.html).

## Form submission with full phone

A `computed` joins `callingCode` and `localPhone` into the international number:

```vue
<script setup lang="ts">
import { computed } from 'vue'
import { usePhoneNumber } from '@erag/phone-number-vue'

const { selectedCountry, countryOptions, localPhone, callingCode, isValid, handleInput } =
  usePhoneNumber({ countryCode: 'IN' })

const fullPhone = computed(() =>
  callingCode.value && localPhone.value
    ? `${callingCode.value}${localPhone.value}`
    : ''
)

function submit() {
  if (!isValid.value) return
  console.log('Submitting:', fullPhone.value)
  // e.g. fetch('/api/register', { method: 'POST', body: JSON.stringify({ phone: fullPhone.value }) })
}
</script>

<template>
  <form @submit.prevent="submit">
    <select v-model="selectedCountry">
      <option v-for="c in countryOptions" :key="c.key" :value="c">
        {{ c.isoCode2 }} — {{ c.name }} ({{ c.countryCodes?.[0] }})
      </option>
    </select>

    <input
      v-model="localPhone"
      @input="handleInput"
      inputmode="numeric"
      placeholder="Phone number"
    />

    <p v-if="localPhone && !isValid" style="color:red">
      Enter a valid phone number for {{ selectedCountry?.name }}
    </p>

    <button type="submit" :disabled="!isValid">Submit</button>
  </form>
</template>
```

## With Inertia.js (`@inertiajs/vue3`)

The package does not depend on Inertia. Keep the phone state in the composable and copy the full number into the Inertia form with a `watch`. Watching both `callingCode` and `localPhone` means `form.phone` also updates when only the country changes:

```vue
<script setup lang="ts">
import { watch } from 'vue'
import { useForm } from '@inertiajs/vue3'
import { usePhoneNumber } from '@erag/phone-number-vue'

const form = useForm({ phone: '' })

const { selectedCountry, countryOptions, localPhone, callingCode, isValid, handleInput } =
  usePhoneNumber()

watch([callingCode, localPhone], ([code, digits]) => {
  form.phone = `${code ?? ''}${digits}`
})

function submit() {
  form.post('/profile/update')
}
</script>

<template>
  <form @submit.prevent="submit">
    <select v-model="selectedCountry">
      <option v-for="c in countryOptions" :key="c.key" :value="c">
        {{ c.isoCode2 }} — {{ c.name }}
      </option>
    </select>

    <input
      v-model="localPhone"
      @input="handleInput"
      inputmode="numeric"
      placeholder="Phone number"
    />

    <p v-if="form.errors.phone">{{ form.errors.phone }}</p>

    <button type="submit" :disabled="form.processing || !isValid">Save</button>
  </form>
</template>
```

`isValid` only checks length in the browser. `form.errors.phone` shows whatever error your Laravel validation returns for the `phone` field.

## Reactive ref as data source

Pass a `ref` to replace the bundled data, for example with countries from an API. The [custom data page](./custom-data.html) explains which options stay reactive.

```vue
<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { usePhoneNumber, type PhoneNumberSharedData } from '@erag/phone-number-vue'

const customData = ref<PhoneNumberSharedData>({ countries: [], dialCodes: [] })

const { selectedCountry, countryOptions, localPhone, callingCode, isValid, handleInput } =
  usePhoneNumber(customData)

onMounted(async () => {
  const res = await fetch('/api/phone-countries')
  customData.value = await res.json()
})
</script>
```

When `customData` is assigned, `countryOptions` and the computed values built on it update.

## Styled with Tailwind CSS

```vue
<script setup lang="ts">
import { usePhoneNumber } from '@erag/phone-number-vue'

const { selectedCountry, countryOptions, localPhone, callingCode, mask, isValid, handleInput } =
  usePhoneNumber({ countryCode: 'IN' })
</script>

<template>
  <div class="flex flex-col gap-2 max-w-sm">
    <label class="text-sm font-medium text-gray-700">Phone Number</label>

    <div class="flex gap-2">
      <select
        v-model="selectedCountry"
        class="rounded-lg border border-gray-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-green-500"
      >
        <option v-for="c in countryOptions" :key="c.key" :value="c">
          {{ c.isoCode2 }} +{{ c.countryCodes?.[0] }}
        </option>
      </select>

      <input
        v-model="localPhone"
        @input="handleInput"
        inputmode="numeric"
        :placeholder="mask"
        class="flex-1 rounded-lg border border-gray-300 px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-green-500"
        :class="{ 'border-red-400': localPhone && !isValid }"
      />
    </div>

    <p class="text-xs text-gray-400">
      {{ callingCode }} · {{ isValid ? 'Valid' : 'Enter a valid number' }}
    </p>
  </div>
</template>
```

To build a typed wrapper composable around these refs, see the [TypeScript types page](./types.html).

::: tip Related guide
[VeeValidate phone number validation in Vue 3](https://erag.in/blog/vee-validate-phone-number-vue.html) connects `usePhoneNumber` to VeeValidate with Zod or Yup.
:::

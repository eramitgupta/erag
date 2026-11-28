---
title: "Custom Country Data in Phone Number Vue"
description: "Give the Vue usePhoneNumber composable your own country records as a plain object or a ref, so the list updates reactively once API data arrives."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-vue/docs/custom-data.md
</div>

# Custom Country Data for the Vue Composable

The Vue composable takes its data as a plain object or as a `Ref`. Inside, the country list is a `computed` that calls `unref` on what you passed. When you assign new data to the ref, `countryOptions`, `selectedCountry`, `callingCode`, `mask` and `isValid` all re-compute. Without `countries`, the 246 countries bundled with `@erag/phone-number-vue` are used.

The argument types are on the [types page](./types.html), and how each option is read is in the [API reference](./api.html).

## Passing a static object

```ts
import { usePhoneNumber, type PhoneNumberSharedData } from '@erag/phone-number-vue'

const customData: PhoneNumberSharedData = {
  countries: [
    {
      name: 'India',
      key: 'in',
      isoCode2: 'IN',
      countryCodes: ['91'],
      phone_lengths: [10],
    },
    {
      name: 'United States',
      key: 'us',
      isoCode2: 'US',
      countryCodes: ['1'],
      phone_lengths: [10],
    },
  ],
  dialCodes: [],
}

const phone = usePhoneNumber(customData)
```

## Limiting the bundled list

Filter the exported `countries` array to offer only some countries:

```vue
<script setup lang="ts">
import { countries, usePhoneNumber } from '@erag/phone-number-vue'

const { selectedCountry, countryOptions, localPhone, handleInput } = usePhoneNumber({
  countries: countries.filter((country) => ['IN', 'GB', 'CA'].includes(country.isoCode2 ?? '')),
})
</script>

<template>
  <div>
    <select v-model="selectedCountry">
      <option v-for="c in countryOptions" :key="c.key" :value="c">
        {{ c.isoCode2 }} — {{ c.name }}
      </option>
    </select>
    <input v-model="localPhone" @input="handleInput" inputmode="numeric" />
  </div>
</template>
```

## Passing a reactive ref

When the data is loaded later, pass a `ref` and assign to it. The composable picks up the new list:

```vue
<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { usePhoneNumber, type PhoneNumberSharedData } from '@erag/phone-number-vue'

const data = ref<PhoneNumberSharedData>({ countries: [], dialCodes: [] })

const { selectedCountry, countryOptions, localPhone, callingCode, isValid, handleInput } =
  usePhoneNumber(data)

onMounted(async () => {
  const response = await fetch('/api/phone-countries')
  data.value = await response.json()
  // countryOptions updates on its own
})
</script>
```

Two details of the ref approach:

- Only `countries` is reactive. `countryCode` and `phone` are read once, when `usePhoneNumber` is called, so putting them in the loaded data later has no effect.
- The selected country is looked up by `key`, `name`, `isoCode2`, `isoCode3`, `iso2` or `iso3`, ignoring case. The default `IN` matches as soon as a record with `isoCode2: 'IN'` or `key: 'in'` is in the list.

## Country data shape

Records can use snake_case or camelCase length fields:

```ts
{
  name: 'India',
  key: 'in',
  isoCode2: 'IN',
  isoCode3: 'IND',
  countryCodes: ['91'],
  phone_lengths: [10],       // or phoneLengths: [10]
  phone_length: 10,          // or phoneLength: 10
  phone_max_length: 10,      // or phoneMaxLength: 10
}
```

The composable uses only the first length field that is set, checking `phone_lengths`, `phoneLengths`, `phone_length`, `phoneLength`, `phone_max_length` and `phoneMaxLength` in that order. With none set, the bundled metadata for the ISO2 code gives the lengths. The digit groups in `mask` always come from that bundled metadata, whatever lengths you set.

`callingCode` is built from the first entry of `countryCodes`.

::: tip Multiple lengths
Some countries allow more than one valid length. Use the array form:

```ts
phone_lengths: [7, 8, 10]
```
:::

## Accessing bundled data

The bundled data is exported for merging or debugging:

```ts
import { countries, dialCodes, phoneNumberData } from '@erag/phone-number-vue'

console.log(countries.length)    // 246
console.log(dialCodes.length)    // 574
console.log(phoneNumberData)     // { countries, dialCodes }
```

The [examples page](./examples.html) shows the ref approach inside a full component, and [basic usage](./usage.html) covers the starting country and value.

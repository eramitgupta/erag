---
title: "Custom Country Data in Phone Number React"
description: "Replace the bundled country list in the React usePhoneNumber hook with your own records, including data loaded in useEffect and held in useState."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/custom-data.md
</div>

# Custom Country Data for the React Hook

`usePhoneNumber` reads `options.countries` on every render. In React that means you can keep a country list in component state, replace it with `setState`, and the hook uses the new list on the next render. When `countries` is missing, the hook falls back to the 246 countries bundled with `@erag/phone-number-react`.

The full option list is in the [API reference](./api.html), and the record fields are typed on the [types page](./types.html).

## Passing a static object

Define the data outside the component so the same array is used on every render:

```tsx
import { usePhoneNumber, type PhoneNumberSharedData } from '@erag/phone-number-react'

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

export function PhoneField() {
  const phone = usePhoneNumber(customData)

  return <input value={phone.localPhone} onChange={phone.handleInput} />
}
```

## Limiting the bundled list

You can also filter the exported `countries` array and pass the result:

```tsx
import { countries, usePhoneNumber } from '@erag/phone-number-react'

const allowedCountries = countries.filter((country) =>
  ['IN', 'GB', 'CA'].includes(country.isoCode2 ?? '')
)

export function LimitedPhoneField() {
  const phone = usePhoneNumber({ countries: allowedCountries })

  return (
    <select
      value={phone.selectedCountry?.isoCode2 ?? ''}
      onChange={(e) =>
        phone.handleInput(
          phone.countryOptions.find((c) => (c.isoCode2 ?? c.key) === e.target.value) ?? ''
        )
      }
    >
      {phone.countryOptions.map((c) => (
        <option key={c.key} value={c.isoCode2 ?? c.key}>
          {c.isoCode2} — {c.name}
        </option>
      ))}
    </select>
  )
}
```

## Loading data with `useEffect`

Keep the data in `useState` and fill it after mount:

```tsx
import { useState, useEffect } from 'react'
import { usePhoneNumber, type PhoneNumberSharedData } from '@erag/phone-number-react'

export function PhoneWithApiData() {
  const [data, setData] = useState<PhoneNumberSharedData>({
    countries: [],
    dialCodes: [],
  })

  useEffect(() => {
    fetch('/api/phone-countries')
      .then((res) => res.json())
      .then(setData)
  }, [])

  const phone = usePhoneNumber(data)

  // After setData runs, the next render gets the loaded countries
  return (
    <select
      value={phone.selectedCountry?.isoCode2 ?? ''}
      onChange={(e) =>
        phone.handleInput(
          phone.countryOptions.find((c) => (c.isoCode2 ?? c.key) === e.target.value) ?? ''
        )
      }
    >
      {phone.countryOptions.map((c) => (
        <option key={c.key} value={c.isoCode2 ?? c.key}>
          {c.isoCode2} — {c.name}
        </option>
      ))}
    </select>
  )
}
```

Two things to know about loaded data in React:

- `countryCode` and `phone` are read only on the first render. If the loaded object contains them, they do not change the selected country or the digits after mount.
- The selected country is looked up by `key`, `name`, `isoCode2`, `isoCode3`, `iso2` or `iso3`, ignoring case. The default `IN` matches as soon as a record with `isoCode2: 'IN'` or `key: 'in'` arrives.

## Country data shape

Each record can use snake_case or camelCase length fields:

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

Only the first length field that is set is used, in this order: `phone_lengths`, `phoneLengths`, `phone_length`, `phoneLength`, `phone_max_length`, `phoneMaxLength`. If none is set, the bundled metadata for the ISO2 code supplies the lengths. The digit groups in `mask` always come from that bundled metadata, so they do not change when you set your own lengths.

`callingCode` is the first entry of `countryCodes` with a `+` in front.

::: tip Multiple lengths
Some countries allow more than one valid length. Use the array form:

```ts
phone_lengths: [7, 8, 10]
```
:::

## Accessing bundled data

The bundled data is exported for merging or debugging:

```ts
import { countries, dialCodes, phoneNumberData } from '@erag/phone-number-react'

console.log(countries.length)    // 246
console.log(dialCodes.length)    // 574
console.log(phoneNumberData)     // { countries, dialCodes }
```

The [examples page](./examples.html) has a complete form that loads countries from an API, and [basic usage](./usage.html) covers the default country and pre-filled values.

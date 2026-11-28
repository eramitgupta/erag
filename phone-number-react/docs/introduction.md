---
title: "What the React Phone Number Hook Does"
description: "Overview of @erag/phone-number-react: what the usePhoneNumber hook keeps in React state, when it suits your form, and what it leaves to your own JSX."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/introduction.md
</div>

# Introduction to Phone Number React

`@erag/phone-number-react` gives a React function component one hook, `usePhoneNumber`, that holds the state of a phone field: the selected country and the local digits. Both are stored with `useState` inside the hook, so a keystroke or a country change triggers an ordinary re-render, and the values you read in JSX on that render are current.

The hook renders nothing. You write the `<select>` and `<input>` yourself, give the input `phone.localPhone` as its controlled `value`, and give it `phone.handleInput` as its `onChange`. The [package home](./) shows a minimal component you can copy.

## What the hook keeps track of

- The selected country. It starts as India (`IN`) unless you pass a `countryCode` option.
- The local digits. Non-digit characters are removed, a leading calling code is removed, and the result is cut to the country's maximum length.
- The calling code for the selected country, for example `+91`.
- A mask pattern for the selected country, for example `+91 ##### #####` for India or `+1 (###) ###-####` for Canada.
- A validity flag that is `true` when the digit count matches one of the country's allowed lengths.
- The country list, for rendering options. The bundled list has 246 countries.

## When it is a good fit

Use `@erag/phone-number-react` when:

- Your app already has its own input, select or combobox components and you only need the phone logic behind them.
- You want the field to reject extra digits for the chosen country without adding a masking library.
- You want validation based on the chosen country's phone lengths rather than one global rule.
- You use TypeScript and want typed state and handlers. Declarations ship with the package.

## When to pick something else

The package is logic only. It has no styles, no flag images and no dropdown component. If you want a ready-made, styled phone input, this hook is not that. It also checks length only; it does not tell you whether a number is assigned or reachable.

## How it fits into a React component

Call the hook at the top level of a function component, like any other hook:

```tsx
import { usePhoneNumber } from '@erag/phone-number-react'

export function PhoneField() {
  const phone = usePhoneNumber()

  return (
    <input value={phone.localPhone} onChange={phone.handleInput} placeholder={phone.mask} />
  )
}
```

Every render calls the hook again and gets plain values back: strings, a boolean, an array and a function. There are no refs or subscriptions to clean up. The `countries` you pass are read on each render, while `countryCode` and `phone` only seed the initial state.

## Package details

| Property        | Value                                          |
| --------------- | ---------------------------------------------- |
| Package name    | `@erag/phone-number-react`                     |
| Version         | `1.0.2`                                        |
| Framework       | React `^18.0.0 \|\| ^19.0.0` (peer dependency)|
| Language        | TypeScript                                     |
| Module format   | ESM                                            |
| License         | MIT                                            |
| Repository      | [github.com/eramitgupta/phone-number-react](https://github.com/eramitgupta/phone-number-react) |

## Where to go next

Start with [installation](./installation.html), then wire up a field with [basic usage](./usage.html). The [API reference](./api.html) lists every return value, and the [contributing guide](./contributing.html) explains how to report a bug or send a fix.

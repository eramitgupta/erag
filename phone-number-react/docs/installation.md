---
title: "Install the React Phone Number Hook"
description: "Install @erag/phone-number-react with npm, yarn or pnpm, check the React 18 or 19 peer dependency, and confirm the usePhoneNumber hook import works."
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/installation.md
</div>

# Installing Phone Number React

`@erag/phone-number-react` lists React `^18.0.0 || ^19.0.0` as its only peer dependency and has no runtime dependencies of its own. The build marks React as external, so the hook runs on the same copy of React your app already uses.

If you are not sure this package is what you need, the [introduction](./introduction.html) explains what the hook does and does not do.

## Install the package

::: code-group

```bash [npm]
npm install @erag/phone-number-react
```

```bash [yarn]
yarn add @erag/phone-number-react
```

```bash [pnpm]
pnpm add @erag/phone-number-react
```

:::

## Requirements

| Requirement | Version |
| ----------- | ------- |
| React | `^18.0.0 \|\| ^19.0.0` |
| TypeScript | Optional. Type declarations ship in the package. |

The package is published as an ES module only. Its `exports` field has an `import` entry and no `require` entry.

## Check that it works

Render a small component that calls the hook. With the bundled data it should print `india +91`, the default country and its calling code (bundled country names are lowercase):

```tsx
import { usePhoneNumber } from '@erag/phone-number-react'

export function PhoneInstallCheck() {
  const phone = usePhoneNumber()

  return (
    <p>
      {phone.selectedCountry?.name} {phone.callingCode}
    </p>
  )
}
```

`usePhoneNumber` is a hook, so the usual rules of hooks apply: call it at the top level of a function component or of another custom hook, not inside a condition or loop.

## What is included

The package exports:

- `usePhoneNumber`, the hook
- `countries`, the bundled country records
- `dialCodes`, the bundled dial-code records
- `phoneNumberData`, an object holding both lists
- TypeScript types for all of the above, described on the [types page](./types.html)

```ts
import {
  usePhoneNumber,
  countries,
  dialCodes,
  phoneNumberData,
} from '@erag/phone-number-react'
```

## Next step

Go to [basic usage](./usage.html) to connect the hook to a controlled select and input, or open the [API reference](./api.html) for the full list of return values. The [Phone Number React home page](./) has a short summary of the whole package.

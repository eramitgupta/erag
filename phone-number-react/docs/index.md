---
layout: home
title: "Phone Number React: usePhoneNumber Hook for Phone Fields"
titleTemplate: false
description: "usePhoneNumber is a headless React hook for phone fields: it keeps country and digits in state and gives JSX a calling code, mask and length check."
hero:
  name: 'Phone Number React'
  text: 'A phone field hook for React components'
  tagline: 'usePhoneNumber keeps the selected country and the typed digits in React state, then hands your JSX the calling code, a mask pattern and a length check. You bring the inputs.'
  image:
    src: /phone-react.svg
    alt: Phone Number React Logo
  actions:
    - theme: brand
      text: Get Started
      link: /installation.html
    - theme: alt
      text: API Reference
      link: /api.html

features:
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><circle cx="12" cy="12" r="10"></circle><line x1="2" y1="12" x2="22" y2="12"></line><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"></path></svg>'
    title: Country in React State
    details: 'The selected country lives in useState inside the hook. Choose from 246 bundled countries, each with ISO and calling codes.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><line x1="4" y1="9" x2="20" y2="9"></line><line x1="4" y1="15" x2="20" y2="15"></line><line x1="10" y1="3" x2="8" y2="21"></line><line x1="16" y1="3" x2="14" y2="21"></line></svg>'
    title: Cleaned on Every Change
    details: 'Pass handleInput to onChange. Non-digits are dropped and the value is cut to the country maximum length before the next render.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"></path><polyline points="22 4 12 14.01 9 11.01"></polyline></svg>'
    title: Length Validation
    details: 'isValid is a plain boolean worked out on each render from the selected country allowed lengths. Use it to disable a submit button.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><rect x="3" y="3" width="18" height="18" rx="2" ry="2"></rect><line x1="3" y1="9" x2="21" y2="9"></line><line x1="9" y1="21" x2="9" y2="9"></line></svg>'
    title: Mask Pattern String
    details: 'mask is a string such as +91 ##### ##### that you can drop into a placeholder. No masking library is involved.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><path d="M22 16.92v3a2 2 0 0 1-2.18 2 19.79 19.79 0 0 1-8.63-3.07 19.5 19.5 0 0 1-6-6 19.79 19.79 0 0 1-3.07-8.67A2 2 0 0 1 4.11 2h3a2 2 0 0 1 2 1.72 12.84 12.84 0 0 0 .7 2.81 2 2 0 0 1-.45 2.11L8.09 9.91a16 16 0 0 0 6 6l1.27-1.27a2 2 0 0 1 2.11-.45 12.84 12.84 0 0 0 2.81.7A2 2 0 0 1 22 16.92z"></path></svg>'
    title: Calling Code
    details: 'callingCode gives the selected country code, for example +91, ready to join with localPhone when the form is sent.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><rect x="4" y="4" width="16" height="16" rx="2" ry="2"></rect><rect x="9" y="9" width="6" height="6"></rect><line x1="9" y1="1" x2="9" y2="4"></line><line x1="15" y1="1" x2="15" y2="4"></line><line x1="9" y1="20" x2="9" y2="23"></line><line x1="15" y1="20" x2="15" y2="23"></line><line x1="20" y1="9" x2="23" y2="9"></line><line x1="20" y1="15" x2="23" y2="15"></line><line x1="1" y1="9" x2="4" y2="9"></line><line x1="1" y1="15" x2="4" y2="15"></line></svg>'
    title: Your Own JSX
    details: 'The hook renders nothing. Use a native select, a headless UI library or the components from your design system.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><line x1="16.5" y1="9.4" x2="7.5" y2="4.21"></line><polygon points="12 22.08 12 12 3 6.92 3 17.08 12 22.08"></polygon><polygon points="12 12 21 6.92 21 17.08 12 22.08"></polygon><polygon points="12 2 3 6.92 12 12 21 6.92 12 2"></polygon><line x1="12" y1="22.08" x2="12" y2="12"></line></svg>'
    title: Bundled Country Data
    details: 'Country and dial-code records ship with the package. Pass your own countries array, even one held in state, to replace them.'
  - icon: '<svg viewBox="0 0 24 24" width="24" height="24" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round" class="feat-icon"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"></path></svg>'
    title: Typed for React 18 and 19
    details: 'TypeScript declarations cover the options, return values and data records. React 18 or 19 is the only peer dependency.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/phone-number-react/docs/index.md
</div>


<PhonePlayground />

## What Phone Number React does

`@erag/phone-number-react` exports one hook, `usePhoneNumber`, for building a phone number field in a React app. It keeps two pieces of state, the selected country and the local digits, and works out the rest from them on each render: the calling code, a mask pattern, and an `isValid` flag based on the country's allowed lengths. The package ships 246 country records and 574 dial-code records, and its only peer dependency is React 18 or 19.

It does not draw anything. You keep your own `<select>` and `<input>`, and the hook tells them what to show.

## A minimal React component

```tsx
import { usePhoneNumber } from '@erag/phone-number-react'

export function PhoneInput() {
  const phone = usePhoneNumber()

  return (
    <label>
      Phone number
      <input value={phone.localPhone} onChange={phone.handleInput} placeholder={phone.mask} />
      <small>{phone.callingCode}</small>
      <small>{phone.isValid ? 'Valid phone number' : 'Enter a valid phone number'}</small>
    </label>
  )
}
```

`phone.localPhone` is the controlled value and `phone.handleInput` is the change handler. The default country is India, which allows 10 local digits, so an eleventh digit is cut off before the next render. The [basic usage guide](./usage.html) adds the country select.

## Using it in a Laravel and Inertia form

The package has no Laravel or Inertia dependency. In an Inertia React page you keep the phone state in the hook and copy `callingCode` plus the digits into your `useForm` data before posting. The length check runs in the browser only, so Laravel should still validate the number on the server. The [examples page](./examples.html) has a full Inertia profile form.

## Where to start

- [Introduction](./introduction.html): what the hook tracks and when to use it
- [Installation](./installation.html): npm, yarn and pnpm commands
- [API reference](./api.html): every option and return value
- [Custom data](./custom-data.html): replacing the bundled country list
- [TypeScript types](./types.html): the exported interfaces
- [Contributing](./contributing.html): issues and pull requests

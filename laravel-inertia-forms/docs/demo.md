---
title: 'Live Demo'
aside: false
description: 'Try real Laravel form classes rendered by the Inertia Forms Vue component: switch forms, change the accent color, and inspect the submitted data.'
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
  Are you an LLM? You can read better optimized documentation at https://raw.githubusercontent.com/eramitgupta/erag/main/laravel-inertia-forms/docs/demo.md
</div>


<div class="doc-category">Overview</div>

# Live Demo

Every form below is a real PHP form class from this page, serialized with `json_encode()` and rendered by the Vue `<Form>` component. Each one has a Laravel Rust version in its code below. Pick a form, change the accent color, fill it in, and press submit.

<FormPlayground />

::: info What happens on submit
The demo passes an `onBeforeSubmit` callback to `<Form>`. It checks required fields in the browser and returns `false`, so nothing is sent to a server. In your app, the same form posts to Laravel and the `#[Validate]` attribute validates it on the server. In Laravel Rust, `validate()` does it.
:::

## The form classes

Fifteen form classes: one that shows every field type, one built from custom fields, three that show the newer features, and ten real-world forms with conditional fields.

- **Onboarding wizard** is a three-step [wizard](/concepts/wizard): each fieldset is a step with an icon, and Continue checks the step on the server. It also uses a [Slug](/fields/slug), an [OTP Input](/fields/otp-input) and a [Callout](/fields/display#callout).
- **Landing page** combines a [Slug](/fields/slug), a structured [Link](/fields/link), [Blocks](/fields/blocks), a [Repeater](/fields/repeater), [display helpers](/fields/display), and two [Submit](/fields/submit#intent-string-value-string-key-intent) buttons with different intents.
- **Support chat** is a single [Composer](/fields/composer) with attachments and quick replies. It uses `resetOnSuccess`, so the box clears after each send.

:::: details AllFieldsForm

::: code-group

<<< ../demo/AllFieldsForm.php [Laravel (PHP)]

<<< ../demo/rust/all_fields_form.rs [Laravel Rust]

:::

::::

:::: details CustomFieldsForm

::: code-group

<<< ../demo/CustomFieldsForm.php [Laravel (PHP)]

<<< ../demo/rust/custom_fields_form.rs [Laravel Rust]

:::

::::

:::: details OnboardingWizardForm

::: code-group

<<< ../demo/OnboardingWizardForm.php [Laravel (PHP)]

<<< ../demo/rust/onboarding_wizard_form.rs [Laravel Rust]

:::

::::

:::: details LandingPageForm

::: code-group

<<< ../demo/LandingPageForm.php [Laravel (PHP)]

<<< ../demo/rust/landing_page_form.rs [Laravel Rust]

:::

::::

:::: details SupportChatForm

::: code-group

<<< ../demo/SupportChatForm.php [Laravel (PHP)]

<<< ../demo/rust/support_chat_form.rs [Laravel Rust]

:::

::::

:::: details ProductLaunchForm

::: code-group

<<< ../demo/ProductLaunchForm.php [Laravel (PHP)]

<<< ../demo/rust/product_launch_form.rs [Laravel Rust]

:::

::::

:::: details ProjectKickoffForm

::: code-group

<<< ../demo/ProjectKickoffForm.php [Laravel (PHP)]

<<< ../demo/rust/project_kickoff_form.rs [Laravel Rust]

:::

::::

:::: details SupportTriageForm

::: code-group

<<< ../demo/SupportTriageForm.php [Laravel (PHP)]

<<< ../demo/rust/support_triage_form.rs [Laravel Rust]

:::

::::

:::: details EventSessionForm

::: code-group

<<< ../demo/EventSessionForm.php [Laravel (PHP)]

<<< ../demo/rust/event_session_form.rs [Laravel Rust]

:::

::::

:::: details CampaignPlanForm

::: code-group

<<< ../demo/CampaignPlanForm.php [Laravel (PHP)]

<<< ../demo/rust/campaign_plan_form.rs [Laravel Rust]

:::

::::

:::: details HiringPipelineForm

::: code-group

<<< ../demo/HiringPipelineForm.php [Laravel (PHP)]

<<< ../demo/rust/hiring_pipeline_form.rs [Laravel Rust]

:::

::::

:::: details SubscriptionBillingForm

::: code-group

<<< ../demo/SubscriptionBillingForm.php [Laravel (PHP)]

<<< ../demo/rust/subscription_billing_form.rs [Laravel Rust]

:::

::::

:::: details ClinicIntakeForm

::: code-group

<<< ../demo/ClinicIntakeForm.php [Laravel (PHP)]

<<< ../demo/rust/clinic_intake_form.rs [Laravel Rust]

:::

::::

:::: details PropertyBookingForm

::: code-group

<<< ../demo/PropertyBookingForm.php [Laravel (PHP)]

<<< ../demo/rust/property_booking_form.rs [Laravel Rust]

:::

::::

:::: details EditorialCalendarForm

::: code-group

<<< ../demo/EditorialCalendarForm.php [Laravel (PHP)]

<<< ../demo/rust/editorial_calendar_form.rs [Laravel Rust]

:::

::::

## Custom fields in this demo

The **Custom fields** form uses three field types that are not part of the package: `Rating`, `CodeInput` and `QuantityStepper`. Each one is a small PHP class (or Rust struct) plus a frontend component registered through the `components` prop. See [Custom Fields](/frontend/custom-fields) for the full guide.

:::: details Rating

::: code-group

<<< ../demo/Fields/Rating.php [Laravel (PHP)]

<<< ../demo/rust/fields/rating.rs [Laravel Rust]

:::

::::

:::: details CodeInput

::: code-group

<<< ../demo/Fields/CodeInput.php [Laravel (PHP)]

<<< ../demo/rust/fields/code_input.rs [Laravel Rust]

:::

::::

:::: details QuantityStepper

::: code-group

<<< ../demo/Fields/QuantityStepper.php [Laravel (PHP)]

<<< ../demo/rust/fields/quantity_stepper.rs [Laravel Rust]

:::

::::

::: code-group

<<< ./.vitepress/theme/components/fields/Rating.vue [Rating.vue]

<<< ./.vitepress/theme/components/fields/CodeInput.vue [CodeInput.vue]

<<< ./.vitepress/theme/components/fields/QuantityStepper.vue [QuantityStepper.vue]

:::

```vue
<Form :form="form" :components="{ Rating, CodeInput, QuantityStepper }" />
```

## Render it in your app

Pass the form from a controller, then render it with one component. The `accent` prop sets the theme color, and you can also set it in PHP with `->accent('#059669')`.

::: code-group

```php [Laravel (PHP)]
use App\Forms\EventSessionForm;
use Inertia\Inertia;

public function create()
{
    return Inertia::render('EventSession', [
        'form' => EventSessionForm::make(),
    ]);
}
```

```rust [Laravel Rust]
use erag_inertia_forms::Form;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::forms::event_session_form::EventSessionForm;

pub async fn create(request: Request) -> laravel::Result<Page> {
    Ok(inertia::render(
        "EventSession",
        props! {
            form => EventSessionForm::make().to_props(&request).await?,
        },
    ))
}
```

:::

::: code-group

```vue [Vue]
<script setup lang="ts">
import { Form, type FormSchema } from '@erag/inertia-forms-vue';

defineProps<{ form: FormSchema }>();
</script>

<template>
    <Form :form="form" accent="#059669" />
</template>
```

```tsx [React]
import { Form, type FormSchema } from '@erag/inertia-forms-react';

export default function EventSession({ form }: { form: FormSchema }) {
    return <Form form={form} accent="#059669" />;
}
```

```svelte [Svelte]
<script lang="ts">
    import { Form, type FormSchema } from '@erag/inertia-forms-svelte';

    let { form }: { form: FormSchema } = $props();
</script>

<Form {form} accent="#059669" />
```

:::

Next, follow the [Quick Start](/guide/quick-start) to build your first form, or read about [styling](/frontend/styling).

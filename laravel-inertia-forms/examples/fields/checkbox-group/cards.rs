// #region example
use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields::CheckboxGroup;
use erag_inertia_forms::prelude::*;

CheckboxGroup::make("channels")
    .label("Notify me by")
    .options([
        SelectOption::new("email", "Email").description("A summary once a day"),
        SelectOption::new("sms", "SMS").description("Only for urgent alerts"),
        SelectOption::new("push", "Push").description("On your phone and desktop"),
        SelectOption::new("fax", "Fax").description("Retired").disabled(true),
    ])
    .columns(2)
    .required()
// #endregion example

// #region example
use erag_inertia_forms::fields::CheckboxGroup;

CheckboxGroup::make("topics")
    .options([
        ("news", "Product news"),
        ("tips", "Tips and tutorials"),
        ("events", "Events"),
    ])
    .inline()
// #endregion example

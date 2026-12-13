// #region example
use erag_inertia_forms::FormInstance;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Fieldset, Submit, TextInput, Textarea, Toggle};
use erag_inertia_forms::prelude::*;

pub struct EmployeeForm {
    pub role: String,
    pub is_own_record: bool,
}

impl Form for EmployeeForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Profile").columns(2).fields(fields![
                TextInput::make("name").required(),
                TextInput::make("job_title"),
            ]),
            Fieldset::make("Compensation")
                .description("Only HR and admins get this section.")
                .authorize(["hr", "admin"].contains(&self.role.as_str()))
                .columns(2)
                .fields(fields![
                    TextInput::make("salary").number().prefix("€").required(),
                    Combobox::make("pay_band").options(["A", "B", "C"]),
                    Toggle::make("bonus_eligible")
                        .authorize(self.role == "admin")
                        .authorized_unless(self.is_own_record)
                        .column_span(2),
                ]),
            Textarea::make("internal_notes")
                .rows(2)
                .authorized_unless(self.role == "viewer"),
            Submit::make("Save employee"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/employees")
    }
}

FormInstance::new(EmployeeForm {
    // In your app: user.role and employee.id == user.id
    role: "hr".into(),
    is_own_record: false,
})
// #endregion example

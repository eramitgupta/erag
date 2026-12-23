// #region example
use erag_inertia_forms::FormInstance;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

pub struct InviteForm {
    /// The roles to choose from, as `(value, label)` pairs.
    pub roles: Vec<(String, String)>,
    pub can_invite_admins: bool,
}

impl Form for InviteForm {
    fn fields(&self) -> Vec<Item> {
        let mut roles = self.roles.clone();
        if self.can_invite_admins {
            roles.insert(0, ("admin".into(), "Admin".into()));
        }

        fields![
            TextInput::make("email").email().required(),
            Combobox::make("role")
                .options(roles)
                .default("viewer")
                .required()
                .when(self.can_invite_admins, |field| {
                    field.help("Admins can manage billing and members.")
                }),
            Textarea::make("message")
                .placeholder("Optional note for the invite email")
                .rows(2),
            Submit::make("Send invite"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/team/invitations")
    }
}

FormInstance::new(InviteForm {
    roles: vec![("editor".into(), "Editor".into()), ("viewer".into(), "Viewer".into())],
    can_invite_admins: true,
})
// #endregion example

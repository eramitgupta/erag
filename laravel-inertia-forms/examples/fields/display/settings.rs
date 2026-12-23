// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    Callout, Combobox, Fieldset, Heading, Html, Separator, Spacing, Submit, Text, TextInput, Toggle,
};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct WorkspaceSettingsForm;

impl Form for WorkspaceSettingsForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Workspace").columns(2).fields(fields![
                TextInput::make("name").required(),
                Combobox::make("timezone")
                    .options([
                        ("UTC", "UTC"),
                        ("Asia/Kolkata", "Asia/Kolkata"),
                        ("Europe/Berlin", "Europe/Berlin"),
                    ])
                    .default("UTC"),
                Separator::make().spacing(Spacing::Sm),
                Heading::make("Visibility").level(4),
                Text::make("Public workspaces can be found and joined by anyone with the link."),
                Toggle::make("public").label("Public workspace").column_span(2),
                Callout::make("Anyone can join")
                    .body("New members get the Viewer role until an admin changes it.")
                    .warning()
                    .visible_when("public", true),
            ]),
            Fieldset::make("Archive").fields(fields![
                Html::make(r#"Archiving keeps your data. <a href="/docs">Export it</a> if you need a copy elsewhere."#),
                Toggle::make("archived").label("Archive this workspace"),
                Callout::make("Archived workspaces are read-only")
                    .body("Members can still view projects but not change them.")
                    .danger()
                    .visible_when("archived", true),
            ]),
            Submit::make("Save settings").icon("check"),
        ]
    }
}
// #endregion example

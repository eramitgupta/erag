use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Composer, Text};
use erag_inertia_forms::prelude::*;

/// A chat-style reply box: Enter sends, Shift+Enter adds a line, files can be attached.
#[derive(Default)]
pub struct SupportChatForm;

impl Form for SupportChatForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Text::make("Reply to the customer. Attach screenshots or invoices if they help."),
            Composer::make("reply")
                .label("First reply")
                .required()
                .placeholder("Write a reply…")
                .accept(["png", "jpg", "pdf"])
                .max_files(3)
                .max_size(4096)
                .max_length(2000)
                .quick_replies([
                    "Thanks for reaching out!",
                    "Could you share a screenshot?",
                    "This is fixed now."
                ]),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/support-chat").reset_on_success(true)
    }
}

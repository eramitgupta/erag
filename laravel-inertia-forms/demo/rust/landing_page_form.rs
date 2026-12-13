use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    Block, Blocks, Callout, Fieldset, Heading, IconPosition, Link, Repeater, Separator, Slug, Spacing, Submit, Text,
    TextInput, Textarea,
};
use erag_inertia_forms::prelude::*;
use serde_json::json;

/// A landing page editor: blocks, a repeater, links, display helpers
/// and two submit actions (save draft / publish).
#[derive(Default)]
pub struct LandingPageForm;

impl Form for LandingPageForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Page").columns(2).fields(fields![
                Heading::make("Page details").level(3),
                Text::make("The URL follows the title until you change it."),
                TextInput::make("title")
                    .required()
                    .placeholder("Launch faster with Inertia Forms"),
                Slug::make("slug").from("title").prefix("example.test/").required(),
                Link::make("cta")
                    .label("Call to action")
                    .with_label()
                    .label_placeholder("Get started")
                    .with_target()
                    .require_scheme()
                    .allowed_schemes(["https"])
                    .column_span(2),
                Textarea::make("intro")
                    .rows(4)
                    .auto_resize()
                    .max_length(600)
                    .show_character_count()
                    .column_span(2),
            ]),
            Fieldset::make("Content").fields(fields![
                Blocks::make("sections")
                    .label("Sections")
                    .add_action_label("Add section")
                    .blocks(vec![
                        Block::make("hero")
                            .description("Big headline with a summary")
                            .title_from("headline")
                            .fields(fields![
                                TextInput::make("headline").required(),
                                Textarea::make("summary").rows(3)
                            ]),
                        Block::make("quote")
                            .description("Customer quote")
                            .icon("Q")
                            .columns(2)
                            .fields(fields![
                                Textarea::make("quote").required().column_span(2),
                                TextInput::make("author").required(),
                                TextInput::make("company"),
                            ]),
                    ])
                    .default(json!([{
                        "type": "hero",
                        "data": {
                            "headline": "Launch faster",
                            "summary": "Build forms in PHP and render them in your frontend.",
                        },
                    }])),
                Separator::make().spacing(Spacing::Sm),
                Repeater::make("faq")
                    .label("FAQ")
                    .item_label("Question")
                    .title_from("question")
                    .max_items(8)
                    .fields(fields![
                        TextInput::make("question").required(),
                        Textarea::make("answer").rows(2).required()
                    ])
                    .default(json!([{
                        "question": "Do I need a frontend library?",
                        "answer": "No. Every field is built in with Tailwind CSS.",
                    }])),
                Callout::make("Publishing is final")
                    .body("Published pages are visible to everyone right away.")
                    .warning(),
            ]),
            Submit::make("Save draft").secondary().intent("draft"),
            Submit::make("Publish")
                .icon("send")
                .icon_position(IconPosition::Right)
                .intent("publish")
                .processing_label("Publishing…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/landing-page")
    }
}

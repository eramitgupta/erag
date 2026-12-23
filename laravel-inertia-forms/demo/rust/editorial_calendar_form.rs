use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    Block, Blocks, ColorPicker, Combobox, DatePicker, Fieldset, FileUpload, Radio, Slider, Submit, TagsInput,
    TextInput, Textarea, Toggle,
};
use erag_inertia_forms::prelude::*;
use serde_json::json;

/// Schedule an article: the publish time is only needed once it is scheduled.
#[derive(Default)]
pub struct EditorialCalendarForm;

impl Form for EditorialCalendarForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Article").columns(2).fields(fields![
                TextInput::make("headline")
                    .required()
                    .max_length(90)
                    .placeholder("Ten tips for faster forms")
                    .column_span(2),
                Combobox::make("author")
                    .searchable()
                    .required()
                    .clearable()
                    .placeholder("Search authors…")
                    .options([
                        SelectOption::new(1, "Avery Stone").description("avery@example.test"),
                        SelectOption::new(2, "Rowan Example").description("rowan@example.test"),
                        SelectOption::new(3, "Morgan Vale").description("morgan@example.test"),
                        SelectOption::new(4, "Casey Example").description("casey@example.test"),
                        SelectOption::new(5, "Skyler Example").description("skyler@example.test"),
                        SelectOption::new(6, "Aisha Khan").description("aisha@example.test"),
                        SelectOption::new(7, "Ben Carter").description("ben@example.test"),
                        SelectOption::new(8, "Chen Wei").description("chen@example.test"),
                        SelectOption::new(9, "Diego Ruiz").description("diego@example.test"),
                        SelectOption::new(10, "Emma Novak").description("emma@example.test"),
                    ]),
                Radio::make("section")
                    .options([("news", "News"), ("guides", "Guides"), ("opinion", "Opinion")])
                    .buttons()
                    .default("guides"),
                Textarea::make("summary")
                    .rows(3)
                    .auto_resize()
                    .max_length(200)
                    .show_character_count()
                    .column_span(2),
            ]),
            Fieldset::make("Body").fields(fields![
                Blocks::make("body")
                    .label("Body outline")
                    .add_action_label("Add content block")
                    .max_items(12)
                    .blocks(vec![
                        Block::make("section")
                            .description("Heading with notes")
                            .title_from("heading")
                            .fields(fields![
                                TextInput::make("heading").required().max_length(90),
                                Textarea::make("summary").rows(2).auto_resize(),
                            ]),
                        Block::make("quote")
                            .description("Pull quote")
                            .icon("Q")
                            .columns(2)
                            .fields(fields![
                                Textarea::make("text").label("Quote").required().rows(2).column_span(2),
                                TextInput::make("author").required(),
                                TextInput::make("source").placeholder("Book, talk or link"),
                            ]),
                        Block::make("image")
                            .description("Picture with a caption")
                            .icon("I")
                            .fields(fields![
                                FileUpload::make("file").image().max_size(3072),
                                TextInput::make("caption"),
                            ]),
                    ])
                    .default(json!([
                        {"type": "section", "data": {"heading": "Why forms belong in PHP"}},
                        {
                            "type": "quote",
                            "data": {"text": "One class drives the page and the validation.", "author": "Aisha Khan"},
                        },
                    ])),
            ]),
            Fieldset::make("Publishing").columns(2).fields(fields![
                Combobox::make("status")
                    .options([
                        SelectOption::new("draft", "Draft").description("Still being written"),
                        SelectOption::new("review", "In review").description("Waiting for an editor"),
                        SelectOption::new("scheduled", "Scheduled").description("Goes live at a set time"),
                    ])
                    .default("draft"),
                DatePicker::make("publish_at")
                    .with_time()
                    .required()
                    .min_date(laravel::time::today().to_string())
                    .visible_when("status", "scheduled")
                    .clear_when_hidden(),
                TagsInput::make("tags")
                    .suggestions(["laravel", "inertia", "tutorial", "release"])
                    .reorderable(true)
                    .max_tags(5)
                    .column_span(2),
                FileUpload::make("cover_image").image().max_size(3072),
                ColorPicker::make("accent")
                    .label("Accent color")
                    .swatches(["#4f46e5", "#0f766e", "#b45309", "#be123c"])
                    .default("#0f766e"),
                Slider::make("word_target")
                    .label("Word count target")
                    .min(300)
                    .max(3000)
                    .step(100)
                    .default(1200)
                    .column_span(2),
                Toggle::make("featured")
                    .label("Feature on the home page")
                    .on_label("Yes")
                    .off_label("No"),
            ]),
            Submit::make("Save article").processing_label("Saving…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/editorial-calendar")
    }
}

use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    Combobox, DatePicker, Fieldset, Radio, Slider, Submit, TagsInput, TextInput, TimePicker, Toggle,
};
use erag_inertia_forms::prelude::*;

/// Plan an event session: room and meeting link depend on the format.
#[derive(Default)]
pub struct EventSessionForm;

impl Form for EventSessionForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Session").columns(2).fields(fields![
                TextInput::make("title")
                    .required()
                    .placeholder("Building forms with Inertia")
                    .column_span(2),
                DatePicker::make("dates")
                    .label("Session dates")
                    .range()
                    .required()
                    .column_span(2),
                TimePicker::make("starts_at")
                    .label("Start time")
                    .minute_step(15)
                    .required()
                    .clearable(),
                TimePicker::make("ends_at")
                    .label("End time")
                    .minute_step(15)
                    .clearable(),
            ]),
            Fieldset::make("Format").columns(2).fields(fields![
                Radio::make("format")
                    .options([
                        SelectOption::new("in_person", "In person").description("At the venue"),
                        SelectOption::new("online", "Online").description("Live stream only"),
                        SelectOption::new("hybrid", "Hybrid").description("Venue and stream"),
                    ])
                    .default("in_person")
                    .columns(3)
                    .column_span(2),
                Combobox::make("room")
                    .options(["Main hall", "Workshop A", "Workshop B", "Studio"])
                    .required()
                    .visible_when("format", Op::In.value(["in_person", "hybrid"]))
                    .clear_when_hidden(),
                TextInput::make("meeting_link")
                    .url()
                    .required()
                    .placeholder("https://meet.example.com/…")
                    .visible_when("format", Op::In.value(["online", "hybrid"]))
                    .clear_when_hidden(),
                Slider::make("capacity")
                    .min(10)
                    .max(300)
                    .step(10)
                    .default(50)
                    .column_span(2),
                TagsInput::make("speakers")
                    .placeholder("Add a speaker and press Enter")
                    .reorderable(true)
                    .column_span(2),
                Toggle::make("recorded")
                    .label("Record this session")
                    .on_label("Yes")
                    .off_label("No"),
            ]),
            Submit::make("Save session").processing_label("Saving…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/event-session")
    }
}

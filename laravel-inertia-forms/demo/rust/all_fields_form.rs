use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    Callout, Checkbox, CheckboxGroup, ColorPicker, Combobox, DatePicker, Fieldset, FileUpload, Hidden, KeyValue, Link,
    OtpInput, Radio, Repeater, Slider, Slug, Submit, TagsInput, TextInput, Textarea, TimePicker, Toggle,
};
use erag_inertia_forms::prelude::*;
use laravel::validation::Rule;

/// Every field type and its main options on one page.
#[derive(Default)]
pub struct AllFieldsForm;

impl Form for AllFieldsForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Text inputs")
                .description("TextInput types, prefix / suffix and clear button.")
                .columns(2)
                .fields(fields![
                    TextInput::make("full_name")
                        .required()
                        .placeholder("Jane Doe")
                        .clearable(),
                    TextInput::make("email").email().placeholder("jane@example.com"),
                    TextInput::make("password").password().min_length(8),
                    TextInput::make("phone").tel().placeholder("+91 98765 43210"),
                    TextInput::make("website").url().prefix("https://"),
                    TextInput::make("price")
                        .number()
                        .min(0)
                        .step("0.01")
                        .prefix("$")
                        .suffix("USD"),
                    Textarea::make("about")
                        .rows(3)
                        .auto_resize()
                        .max_length(200)
                        .show_character_count()
                        .column_span(2),
                ]),
            Fieldset::make("Selects and lists")
                .description("Custom dropdowns with descriptions, search and chips, key-value rows and tags.")
                .columns(2)
                .fields(fields![
                    Combobox::make("plan").clearable().options([
                        SelectOption::new("free", "Free").description("For side projects"),
                        SelectOption::new("pro", "Pro").description("For growing teams"),
                        SelectOption::new("enterprise", "Enterprise").description("SSO, audit log and support"),
                    ]),
                    Combobox::make("country").searchable().clearable().options([
                        ("IN", "India"),
                        ("US", "United States"),
                        ("GB", "United Kingdom"),
                        ("DE", "Germany"),
                        ("JP", "Japan"),
                    ]),
                    Combobox::make("frameworks")
                        .multiple()
                        .searchable()
                        .clearable()
                        .options(["Laravel", "Inertia", "Vue", "React", "Svelte", "Tailwind CSS"])
                        .column_span(2),
                    KeyValue::make("headers")
                        .label("Request headers")
                        .key_label("Header")
                        .key_placeholder("Accept")
                        .value_placeholder("application/json")
                        .add_action_label("Add header")
                        .column_span(2),
                    TagsInput::make("keywords")
                        .suggestions(["laravel", "inertia", "forms", "tailwind"])
                        .max_tags(6)
                        .reorderable(true)
                        .column_span(2),
                ]),
            Fieldset::make("Choices")
                .description("Radio cards, segmented buttons, checkbox pills and toggles.")
                .columns(2)
                .fields(fields![
                    Radio::make("shipping")
                        .options([
                            SelectOption::new("standard", "Standard").description("3 to 5 business days"),
                            SelectOption::new("express", "Express").description("Next business day"),
                        ])
                        .default("standard")
                        .columns(2)
                        .column_span(2),
                    Radio::make("size")
                        .options(["S", "M", "L", "XL"])
                        .buttons()
                        .default("M"),
                    Radio::make("contact_by")
                        .options([("email", "Email"), ("phone", "Phone"), ("none", "None")])
                        .inline(),
                    CheckboxGroup::make("channels")
                        .options([("email", "Email"), ("sms", "SMS"), ("push", "Push")])
                        .buttons(),
                    CheckboxGroup::make("days")
                        .options([
                            ("mon", "Mon"),
                            ("tue", "Tue"),
                            ("wed", "Wed"),
                            ("thu", "Thu"),
                            ("fri", "Fri")
                        ])
                        .inline(),
                    Toggle::make("notifications")
                        .on_label("On")
                        .off_label("Off")
                        .default(true),
                    Checkbox::make("newsletter").label("Subscribe to the newsletter"),
                ]),
            Fieldset::make("Dates and times")
                .description("Calendar, range, date with time, and time columns.")
                .columns(2)
                .fields(fields![
                    DatePicker::make("start_date")
                        .min_date(laravel::time::today().to_string())
                        .clearable(),
                    DatePicker::make("meeting_at").label("Meeting").with_time().clearable(),
                    DatePicker::make("stay").range().first_day_of_week(1).column_span(2),
                    TimePicker::make("opens_at").minute_step(15).clearable(),
                    TimePicker::make("duration").with_seconds().clearable(),
                ]),
            Fieldset::make("Colors, sliders and files").columns(2).fields(fields![
                ColorPicker::make("brand_color")
                    .swatches(["#4f46e5", "#0ea5e9", "#10b981", "#f59e0b", "#e11d48", "#9333ea"])
                    .default("#7c3aed")
                    .clearable(),
                Slider::make("volume").min(0).max(100).step(5).suffix("%").default(40),
                FileUpload::make("photo").image().max_size(2048),
                FileUpload::make("attachments")
                    .multiple()
                    .max_files(3)
                    .accept(["pdf", "docx"])
                    .max_size(4096),
            ]),
            Fieldset::make("Links, slugs and display")
                .description("Slugs, codes, links and repeating rows.")
                .columns(2)
                .fields(fields![
                    TextInput::make("page_title").placeholder("Hello world"),
                    Slug::make("page_slug").from("page_title").prefix("example.test/"),
                    Link::make("homepage").placeholder("example.test"),
                    OtpInput::make("pin").label("PIN").length(4).password(),
                    Repeater::make("contacts")
                        .item_label("Contact")
                        .title_from("name")
                        .columns(2)
                        .column_span(2)
                        .fields(fields![
                            TextInput::make("name").required(),
                            TextInput::make("email").email()
                        ]),
                    Callout::make("Heads up")
                        .body("Display helpers like this one have no value and are not submitted.")
                        .info(),
                ]),
            Checkbox::make("terms")
                .label("I agree to the terms")
                .rule(Rule::accepted()),
            Hidden::make("source").default("all-fields-demo"),
            Submit::make("Submit all fields").processing_label("Submitting…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/all-fields")
    }
}

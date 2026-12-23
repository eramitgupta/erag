use erag_inertia_forms::Form;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::forms::example_form::ExampleForm;

pub async fn create(request: Request) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Example",
        props! {
            form => ExampleForm::make().to_props(&request).await?,
        },
    ))
}

pub async fn store(mut request: Request) -> laravel::Result<Redirect> {
    // Only visible, authorized fields are validated and returned.
    let values = ExampleForm::make().validate(&mut request).await?;

    // Save values...

    Ok(Redirect::back())
}

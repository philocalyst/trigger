use eyre::Result;
use html::{
    content::{Header, Heading1, Navigation},
    forms::{Form, Input},
    inline_text::Anchor,
    root::{Body, Html},
};

use crate::types::{Movie, Show};

pub fn generate_page(movies: &[Movie], shows: &[Show]) -> Result<Html> {
    let mut root = Html::builder();
    let mut body = Body::builder();

    // Create the body container we're going to adding to
    root.push(body.build());

    Ok(root.build())
}

pub fn create_header() -> Header {
    Header::builder()
        // Site title
        .push(Heading1::builder().text("Trigger").build())
        // Navigation links
        .push(
            Navigation::builder()
                .push(Anchor::builder().href("/").text("Home").build())
                .push(Anchor::builder().href("/about").text("About").build())
                .push(Anchor::builder().href("/contact").text("Contact").build())
                .build(),
        )
        // Search form
        .push(
            Form::builder()
                .method("get")
                .action("/search")
                .push(
                    Input::builder()
                        .type_("search")
                        .name("q")
                        .placeholder("Search…")
                        .build(),
                )
                .push(Input::builder().type_("submit").value("Search").build())
                .build(),
        )
        .build()
}

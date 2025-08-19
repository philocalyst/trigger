use eyre::Result;
use html::{
    content::{Footer, Header, Heading1, Heading2, Main, Navigation},
    forms::{Form, Input},
    inline_text::Anchor,
    media::Image,
    root::{Body, Html},
    text_content::{Division, ListItem, Paragraph, UnorderedList},
};
use tracing::info;

use crate::types::{Movie, Show};

pub fn generate_main_page(movies: &[Movie], shows: &[Show]) -> Result<Html> {
    let mut root = Html::builder();

    // The body is what we're actually adding to
    let mut body = Body::builder();

    info!("Creating and appending header");
    let header = create_header();
    body.push(header);

    info!("Creating and appending main");
    let main = create_main(movies, shows);
    body.push(main);

    info!("Creating and appending the footer");
    let footer = create_footer();
    body.push(footer);

    root.push(body.build());
    Ok(root.build())
}

pub fn create_main(movies: &[Movie], shows: &[Show]) -> Main {
    let mut posters = Vec::new();

    movies
        .iter()
        .for_each(|movie| posters.push(movie.poster.clone()));
    shows
        .iter()
        .for_each(|show| posters.push(show.poster.clone()));

    let mut list = UnorderedList::builder();

    for poster in posters {
        let poster = poster.to_string_lossy().into_owned();

        // We're wrapping each image element in a list item for correctness
        let mut local_element = ListItem::builder();
        let image = Image::builder().src(poster).build();
        local_element.role("image").push(image);

        list.push(local_element.build());
    }

    Main::builder().push(list.build()).build()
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

pub fn create_footer() -> Footer {
    let mut footer = Footer::builder();

    // Footer navigation
    let mut nav = Navigation::builder();
    nav.push(
        Anchor::builder()
            .href("/privacy")
            .text("Privacy Policy")
            .build(),
    );
    nav.push(
        Anchor::builder()
            .href("/terms")
            .text("Terms of Service")
            .build(),
    );
    nav.push(Anchor::builder().href("/contact").text("Contact").build());
    footer.push(nav.build());

    // Copyright
    footer.push(Paragraph::builder().text("All rights reserved.").build());

    footer.build()
}

fn show_page_hero(show: &Show) -> Division {
    let hero_image = Image::builder()
        .src(show.poster.to_string_lossy().into_owned())
        .build();

    let title = Heading2::builder().text(show.name.clone()).build();

    let meta_container = Division::builder()
        .push(show.year.to_string())
        .push(show.episodes.len().to_string())
        .push(show.episodes[0].info.genres[0].to_string())
        .build();

    let summary = Paragraph::builder().text("info text").build();

    Division::builder()
        .push(hero_image)
        .push(title)
        .push(meta_container)
        .push(summary)
        .build()
}

fn show_movie_hero(movie: &Movie) -> Division {
    let hero_image = Image::builder()
        .src(movie.poster.to_string_lossy().into_owned())
        .build();

    let title = Heading2::builder().text(movie.name.clone()).build();

    let meta_container = Division::builder().push(movie.year.to_string()).build();

    let summary = Paragraph::builder().text("info text").build();

    Division::builder()
        .push(hero_image)
        .push(title)
        .push(meta_container)
        .push(summary)
        .build()
}

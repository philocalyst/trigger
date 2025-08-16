use eyre::Result;
use html::root::Html;

use crate::types::{Movie, Show};

pub fn generate_html(movies: &[Movie], shows: &[Show]) -> Result<Html> {
    let mut root = Html::builder();

    Ok(root.build())
}

//! The website of the Kokab Scientific Collaboration.
//!
//! `cargo run` starts the Axum server; `cargo run -- export` writes the same pages to
//! `dist/`, for hosts that only serve files. Both read the content, stylesheet, images
//! and fonts from the working directory.

mod components;
mod content;
mod export;
mod page;
mod photos;
mod server;
mod waveform;

use std::{
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};

use anyhow::{Context, Result, bail};

use content::Site;

const CONTENT: &str = "src/data/site.yaml";
const STATIC: &str = "static";

/// Everything the pages are rendered from.
pub struct Website {
    pub site: Site,
    /// Changes whenever the stylesheet does, so that browsers never use an old one.
    pub style_url: String,
}

impl Website {
    fn load() -> Result<Self> {
        let site = Site::load(Path::new(CONTENT))?;
        for image in site.photos() {
            photos::check(image)?;
        }
        let style_path = Path::new(STATIC).join("style.css");
        let style = fs::read(&style_path)
            .with_context(|| format!("cannot read {}", style_path.display()))?;
        let mut hasher = DefaultHasher::new();
        style.hash(&mut hasher);
        Ok(Self {
            site,
            style_url: format!("/style.css?v={:x}", hasher.finish()),
        })
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match arguments
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => server::serve(Website::load()?).await,
        ["export"] => export::export(&Website::load()?, Path::new("dist")),
        _ => bail!("usage: cargo run [-- export]"),
    }
}

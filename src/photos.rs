//! Profile photos: cropped square, scaled down and recompressed for the web.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use image::{ImageReader, codecs::jpeg::JpegEncoder, imageops::FilterType};

use crate::content::ImageFile;

/// Side of a photo on the page, in CSS pixels. Files are twice this for dense screens.
pub const DISPLAY_SIZE: u32 = 128;

pub fn url(image: &ImageFile) -> String {
    format!("/photos/{image}.jpg")
}

/// Fails if the photo is missing or is not an image.
pub fn check(image: &ImageFile) -> Result<()> {
    let source = source(image);
    open(&source)?
        .into_dimensions()
        .with_context(|| format!("cannot read the profile photo {}", source.display()))?;
    Ok(())
}

/// The photo as a JPEG for the page.
pub fn render(image: &ImageFile) -> Result<Vec<u8>> {
    let source = source(image);
    let photo = open(&source)?
        .decode()
        .with_context(|| format!("cannot read the profile photo {}", source.display()))?
        .resize_to_fill(2 * DISPLAY_SIZE, 2 * DISPLAY_SIZE, FilterType::Lanczos3)
        .into_rgb8();
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 82).encode_image(&photo)?;
    Ok(jpeg)
}

fn source(image: &ImageFile) -> PathBuf {
    Path::new("assets/people").join(&**image)
}

fn open(source: &Path) -> Result<ImageReader<std::io::BufReader<std::fs::File>>> {
    ImageReader::open(source)
        .and_then(ImageReader::with_guessed_format)
        .with_context(|| format!("cannot open the profile photo {}", source.display()))
}

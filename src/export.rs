//! Writes the website as static files.

use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::{STATIC, Website, components, page::Page, photos};

pub fn export(website: &Website, dist: &Path) -> Result<()> {
    if dist.exists() {
        fs::remove_dir_all(dist)?;
    }
    copy_directory(Path::new(STATIC), dist)?;
    for page in Page::ALL {
        if let Some(html) = components::render(website, page) {
            fs::write(dist.join(page.file()), html)?;
        }
    }
    fs::write(dist.join("404.html"), components::render_not_found(website))?;
    for image in website.site.photos() {
        let target = dist.join(&photos::url(image)[1..]);
        fs::create_dir_all(dist.join("photos"))?;
        fs::write(target, photos::render(image)?)?;
    }
    println!("Wrote the website to {}/", dist.display());
    Ok(())
}

fn copy_directory(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from).with_context(|| format!("cannot read {}", from.display()))? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

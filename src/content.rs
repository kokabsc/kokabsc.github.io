//! The shape of the content files in `src/data/`, and its validation.
//!
//! Fields are checked while they are deserialized, so that every error carries the path
//! and line of the offending value.

use std::{fmt, fs, ops::Deref, path::Path};

use anyhow::{Context, Result};
use serde::{
    Deserialize, Deserializer,
    de::{DeserializeOwned, Error},
};
use url::Url;

use crate::page::Page;

#[derive(Clone)]
pub struct Site {
    pub metadata: Metadata,
    pub collaboration: Collaboration,
    pub navigation: Vec<Link>,
    pub hero: Hero,
    pub research: Research,
    pub people: People,
    pub software: Software,
    pub publications: Publications,
}

/// `site.yaml`: everything but the team and the publications, which have their own files.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct General {
    metadata: Metadata,
    collaboration: Collaboration,
    #[serde(default, deserialize_with = "blank_list")]
    navigation: Vec<Link>,
    hero: Hero,
    research: Research,
    software: Software,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub title: Text,
    pub description: Text,
    pub url: WebUrl,
    pub language: Text,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Collaboration {
    pub name: Text,
    #[serde(default, deserialize_with = "blank")]
    pub footer: Option<Text>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub label: Text,
    pub url: LinkTarget,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hero {
    pub introduction: Text,
    #[serde(default, deserialize_with = "blank_list")]
    pub links: Vec<Link>,
    pub waveform: Option<Waveform>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Waveform {
    pub mass_1: Positive,
    pub mass_2: Positive,
    pub start_frequency: Positive,
    pub caption: Text,
    pub axis_label: Text,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Research {
    pub title: Text,
    #[serde(default, deserialize_with = "blank")]
    pub introduction: Option<Text>,
    #[serde(default, deserialize_with = "blank_list")]
    pub areas: Vec<Area>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub title: Text,
    #[serde(default, deserialize_with = "blank")]
    pub description: Option<Text>,
    pub image: ResearchImage,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct People {
    pub title: Text,
    #[serde(default, deserialize_with = "blank")]
    pub introduction: Option<Text>,
    pub founders: Group,
    pub members: Group,
    pub past_members: Group,
}

impl People {
    pub fn groups(&self) -> [&Group; 3] {
        [&self.founders, &self.members, &self.past_members]
    }
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub title: Text,
    #[serde(default, deserialize_with = "blank_list")]
    pub people: Vec<Person>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    pub name: Text,
    #[serde(default, deserialize_with = "blank")]
    pub role: Option<Text>,
    #[serde(default, deserialize_with = "blank")]
    pub affiliation: Option<Text>,
    #[serde(default, deserialize_with = "blank")]
    pub biography: Option<Text>,
    #[serde(default, deserialize_with = "blank")]
    pub image: Option<ImageFile>,
    #[serde(default, deserialize_with = "blank")]
    pub website: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank")]
    pub github: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank")]
    pub orcid: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank")]
    pub google_scholar: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank_list")]
    pub links: Vec<Link>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Software {
    pub title: Text,
    #[serde(default, deserialize_with = "blank")]
    pub introduction: Option<Text>,
    #[serde(default, deserialize_with = "blank_list")]
    pub projects: Vec<Project>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub name: Text,
    pub description: Text,
    #[serde(default, deserialize_with = "blank")]
    pub logo: Option<LogoFile>,
    #[serde(default, deserialize_with = "blank")]
    pub logo_dark: Option<LogoFile>,
    #[serde(default, deserialize_with = "blank")]
    pub repository: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank")]
    pub documentation: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank")]
    pub website: Option<WebUrl>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Publications {
    pub title: Text,
    #[serde(default, deserialize_with = "blank")]
    pub introduction: Option<Text>,
    #[serde(default, deserialize_with = "blank_list")]
    pub papers: Vec<Paper>,
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paper {
    pub title: Text,
    #[serde(deserialize_with = "at_least_one")]
    pub authors: Vec<Text>,
    pub date: Date,
    #[serde(default, deserialize_with = "blank")]
    pub venue: Option<Text>,
    #[serde(default, deserialize_with = "blank")]
    pub arxiv: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank")]
    pub doi: Option<WebUrl>,
    #[serde(default, deserialize_with = "blank")]
    pub pdf: Option<WebUrl>,
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let yaml =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    let document = serde_yaml_ng::Deserializer::from_str(&yaml);
    serde_path_to_error::deserialize(document).map_err(|error| {
        let place = format!(
            "invalid content in {}, at `{}`",
            path.display(),
            error.path()
        );
        anyhow::Error::new(error.into_inner()).context(place)
    })
}

impl Site {
    pub fn load(folder: &Path) -> Result<Self> {
        let General {
            metadata,
            collaboration,
            navigation,
            hero,
            research,
            software,
        } = read(&folder.join("site.yaml"))?;
        let mut site = Self {
            metadata,
            collaboration,
            navigation,
            hero,
            research,
            people: read(&folder.join("team.yaml"))?,
            software,
            publications: read(&folder.join("publications.yaml"))?,
        };
        site.publications
            .papers
            .sort_by(|a, b| str::cmp(&b.date, &a.date));
        site.drop_links_to_empty_pages();
        Ok(site)
    }

    /// Whether the page has anything to show.
    pub fn has(&self, page: Page) -> bool {
        match page {
            Page::Home => true,
            Page::Research => !self.research.areas.is_empty(),
            Page::People => self
                .people
                .groups()
                .iter()
                .any(|group| !group.people.is_empty()),
            Page::Software => !self.software.projects.is_empty(),
            Page::Publications => !self.publications.papers.is_empty(),
        }
    }

    pub fn photos(&self) -> impl Iterator<Item = &ImageFile> {
        self.people
            .groups()
            .into_iter()
            .flat_map(|group| &group.people)
            .filter_map(|person| person.image.as_ref())
    }

    fn drop_links_to_empty_pages(&mut self) {
        let mut navigation = std::mem::take(&mut self.navigation);
        let mut hero_links = std::mem::take(&mut self.hero.links);
        let shown = |link: &Link| Page::from_path(&link.url).is_none_or(|page| self.has(page));
        navigation.retain(shown);
        hero_links.retain(shown);
        self.navigation = navigation;
        self.hero.links = hero_links;
    }
}

/// A string that has been checked by its `TryFrom<String>`.
macro_rules! checked_string {
    ($(#[$doc:meta])* $name:ident, $check:expr) => {
        $(#[$doc])*
        #[derive(Clone, Deserialize)]
        #[serde(try_from = "String")]
        pub struct $name(String);

        impl TryFrom<String> for $name {
            type Error = String;

            fn try_from(value: String) -> Result<Self, String> {
                let value = value.trim();
                let check: fn(&str) -> Result<(), String> = $check;
                check(value).map(|()| Self(value.to_owned()))
            }
        }

        impl Deref for $name {
            type Target = str;

            fn deref(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

checked_string!(
    /// Text that is not blank.
    Text,
    |value| match value {
        "" => Err("a required value is blank".into()),
        _ => Ok(()),
    }
);

checked_string!(
    /// An absolute http(s) address.
    WebUrl,
    check_web_url
);

checked_string!(
    /// An absolute http(s) address, or the path of a page of this site.
    LinkTarget,
    |value| {
        if Page::from_path(value).is_some() {
            Ok(())
        } else if value.starts_with(['/', '#']) {
            Err(format!(
                "`{value}` is not a page of the website; use one of {}",
                Page::ALL.map(Page::path).join(", ")
            ))
        } else {
            check_web_url(value)
        }
    }
);

checked_string!(
    /// A calendar date, year-month-day, so that dates compare as text.
    Date,
    |value| {
        let part = |range: std::ops::Range<usize>| {
            value.get(range).and_then(|part| part.parse::<u32>().ok())
        };
        let shaped = value.len() == 10
            && value.bytes().enumerate().all(|(i, byte)| match i {
                4 | 7 => byte == b'-',
                _ => byte.is_ascii_digit(),
            });
        let days = match (part(0..4), part(5..7)) {
            (Some(year), Some(2)) if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
            (_, Some(2)) => 28,
            (_, Some(4 | 6 | 9 | 11)) => 30,
            (_, Some(1..=12)) => 31,
            _ => 0,
        };
        if shaped && part(8..10).is_some_and(|day| (1..=days).contains(&day)) {
            Ok(())
        } else {
            Err(format!("`{value}` is not a date like 2026-05-04"))
        }
    }
);

impl Date {
    pub fn year(&self) -> &str {
        &self[..4]
    }
}

checked_string!(
    /// The name of a file in `assets/people/`.
    ImageFile,
    |value| {
        let path = Path::new(value);
        let supported = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| {
                ["jpg", "jpeg", "png", "webp"].contains(&ext.to_ascii_lowercase().as_str())
            });
        if path.file_name() != Some(path.as_os_str()) {
            Err(format!(
                "`{value}` must be a file name in assets/people/, without a folder"
            ))
        } else if !supported {
            Err(format!("`{value}` must be a .jpg, .png or .webp file"))
        } else {
            Ok(())
        }
    }
);

checked_string!(
    /// The name of a file in `static/logos/`.
    LogoFile,
    |value| check_file("static/logos", value)
);

checked_string!(
    /// The name of a file in `static/research/`.
    ResearchImage,
    |value| check_file("static/research", value)
);

fn check_file(folder: &str, name: &str) -> Result<(), String> {
    let path = Path::new(name);
    if path.file_name() == Some(path.as_os_str()) && Path::new(folder).join(path).is_file() {
        Ok(())
    } else {
        Err(format!("`{name}` is not a file in {folder}/"))
    }
}

fn check_web_url(value: &str) -> Result<(), String> {
    match Url::parse(value) {
        Ok(url) if matches!(url.scheme(), "http" | "https") => Ok(()),
        _ => Err(format!(
            "`{value}` is not a web address starting with https:// or http://"
        )),
    }
}

#[derive(Clone, Copy, Deserialize)]
#[serde(try_from = "f64")]
pub struct Positive(pub f64);

impl TryFrom<f64> for Positive {
    type Error = String;

    fn try_from(value: f64) -> Result<Self, String> {
        if value.is_finite() && value > 0.0 {
            Ok(Self(value))
        } else {
            Err(format!("{value} must be greater than zero"))
        }
    }
}

/// An optional value for which `key:` and `key: ""` mean the same as no key.
fn blank<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: TryFrom<String, Error = String>,
{
    Option::<String>::deserialize(deserializer)?
        .filter(|value| !value.trim().is_empty())
        .map(|value| T::try_from(value).map_err(D::Error::custom))
        .transpose()
}

/// A list for which `key:` means the same as no key.
fn blank_list<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::deserialize(deserializer)?.unwrap_or_default())
}

fn at_least_one<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let list: Vec<T> = blank_list(deserializer)?;
    if list.is_empty() {
        return Err(D::Error::custom("at least one entry is required"));
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_dates() {
        let valid = |date: &str| Date::try_from(date.to_owned()).is_ok();
        assert!(
            ["2026-05-04", "2024-02-29", "2026-12-31"]
                .into_iter()
                .all(valid)
        );
        assert!(
            ![
                "2026",
                "2026-5-4",
                "2026-13-01",
                "2026-02-29",
                "2026-04-31",
                "2026-05-00",
                "04-05-2026"
            ]
            .into_iter()
            .any(valid)
        );
    }
}

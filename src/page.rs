//! The pages of the website and their addresses.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Research,
    People,
    Software,
    Publications,
}

impl Page {
    pub const ALL: [Self; 5] = [
        Self::Home,
        Self::Research,
        Self::People,
        Self::Software,
        Self::Publications,
    ];

    pub fn path(self) -> &'static str {
        match self {
            Self::Home => "/",
            Self::Research => "/research",
            Self::People => "/people",
            Self::Software => "/software",
            Self::Publications => "/publications",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Home => "home",
            _ => &self.path()[1..],
        }
    }

    /// The file GitHub Pages serves at `path`.
    pub fn file(self) -> String {
        match self {
            Self::Home => "index.html".to_owned(),
            _ => format!("{}.html", self.name()),
        }
    }

    pub fn from_path(path: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|page| page.path() == path)
    }
}

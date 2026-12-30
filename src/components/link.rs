use leptos::prelude::*;

use crate::content::{Link, WebUrl};

/// A link; one that leaves the site is marked with an arrow, and named as external to
/// screen readers.
#[component]
pub fn SiteLink(
    label: String,
    href: String,
    /// Whether the link points at the page it is on.
    #[prop(optional)]
    current: bool,
) -> impl IntoView {
    let external = href.starts_with("http");
    view! {
        <a class="link" href=href aria-current=current.then_some("page")>
            {label}
            {external
                .then(|| {
                    view! {
                        <svg class="external" viewBox="0 0 10 10" aria-hidden="true">
                            <path d="M2 8 8 2M3.5 2H8v4.5" />
                        </svg>
                        <span class="visually-hidden">" (external site)"</span>
                    }
                })}
        </a>
    }
}

/// A row of links. `about` tells apart links that share a label, for screen readers.
#[component]
pub fn LinkList(
    links: Vec<(String, String)>,
    #[prop(optional, into)] about: Option<String>,
) -> impl IntoView {
    (!links.is_empty()).then(|| {
        view! {
            <ul class="links" aria-label=about.map(|about| format!("Links for {about}"))>
                {links
                    .into_iter()
                    .map(|(label, href)| view! { <li><SiteLink label=label href=href /></li> })
                    .collect_view()}
            </ul>
        }
    })
}

/// The links that have a value, with their labels.
pub fn present<const N: usize>(links: [(&str, Option<WebUrl>); N]) -> Vec<(String, String)> {
    links
        .into_iter()
        .filter_map(|(label, url)| Some((label.to_owned(), url?.to_string())))
        .collect()
}

pub fn labelled(links: Vec<Link>) -> impl Iterator<Item = (String, String)> {
    links
        .into_iter()
        .map(|link| (link.label.to_string(), link.url.to_string()))
}

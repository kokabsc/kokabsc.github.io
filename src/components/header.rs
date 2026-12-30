use leptos::prelude::*;

use super::link::{SiteLink, labelled};
use crate::{
    content::{Link, Text},
    page::Page,
};

#[component]
pub fn Header(name: Text, links: Vec<Link>, page: Option<Page>) -> impl IntoView {
    let path = page.map(Page::path);
    view! {
        <header class="site-header">
            <div class="wrap">
                <a class="brand" href="/">
                    <img src="/logo.svg" width="48" height="48" alt="" />
                    {name.to_string()}
                </a>
                <nav aria-label="Main">
                    <ul>
                        {labelled(links)
                            .map(|(label, href)| {
                                let current = path == Some(href.as_str());
                                view! {
                                    <li>
                                        <SiteLink label=label href=href current=current />
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </nav>
                <ThemeToggle />
            </div>
        </header>
    }
}

/// Works through `theme.js`, which also names it; hidden when scripts are off, as the
/// page is then dark.
#[component]
fn ThemeToggle() -> impl IntoView {
    view! {
        <button class="theme-toggle" type="button">
            <svg class="moon" viewBox="0 0 24 24" aria-hidden="true">
                <path d="M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5Z" />
            </svg>
            <svg class="sun" viewBox="0 0 24 24" aria-hidden="true">
                <circle cx="12" cy="12" r="4" />
                <path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4" />
            </svg>
        </button>
    }
}

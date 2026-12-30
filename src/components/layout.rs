use leptos::prelude::*;

use super::{
    header::Header,
    link::{LinkList, labelled},
};
use crate::{
    content::{Collaboration, Link, Metadata},
    page::Page,
};

/// The document around every page. `title` is absent on the home page, and `page` on the
/// "not found" page.
#[component]
pub fn Document(
    metadata: Metadata,
    collaboration: Collaboration,
    navigation: Vec<Link>,
    style_url: String,
    title: Option<String>,
    page: Option<Page>,
    children: Children,
) -> impl IntoView {
    let title = match title {
        Some(title) => format!("{title} | {}", metadata.title),
        None => metadata.title.to_string(),
    };
    let description = metadata.description.to_string();
    let site_url = metadata.url.trim_end_matches('/').to_owned();
    let footer_links = labelled(navigation.clone()).collect();
    let address = page.map(|page| format!("{site_url}{}", page.path()));

    view! {
        <html lang=metadata.language.to_string()>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <title>{title.clone()}</title>
                <meta name="description" content=description.clone() />
                {address
                    .map(|address| {
                        view! {
                            <link rel="canonical" href=address.clone() />
                            <OpenGraph property="og:url" content=address />
                        }
                    })}
                <OpenGraph property="og:type" content="website" />
                <OpenGraph property="og:title" content=title />
                <OpenGraph property="og:description" content=description />
                <OpenGraph property="og:image" content=format!("{site_url}/social.jpg") />
                <meta name="twitter:card" content="summary" />
                <link rel="icon" type="image/png" href="/favicon.png" />
                <link
                    rel="preload"
                    href="/fonts/source-sans-3.woff2"
                    r#as="font"
                    r#type="font/woff2"
                    crossorigin="anonymous"
                />
                <link rel="stylesheet" href=style_url />
                // Inline, so that the theme is set before anything is painted.
                <script inner_html=include_str!("theme.js") />
            </head>
            <body data-page=page.map(Page::name)>
                <a class="skip-link" href="#main">
                    "Skip to content"
                </a>
                {(page == Some(Page::Home))
                    .then(|| {
                        view! {
                            <div class="sky" aria-hidden="true">
                                <div class="black-holes"></div>
                            </div>
                        }
                    })}
                <Header name=collaboration.name links=navigation page=page />
                <main id="main">
                    {children()}
                </main>
                <footer class="site-footer">
                    <div class="wrap">
                        <LinkList links=footer_links />
                        {collaboration.footer.map(|text| view! { <p>{text.to_string()}</p> })}
                    </div>
                </footer>
            </body>
        </html>
    }
}

/// The `view!` macro has no `property` attribute for `<meta>`.
#[component]
fn OpenGraph(property: &'static str, #[prop(into)] content: String) -> impl IntoView {
    leptos::html::meta()
        .attr("property", property)
        .attr("content", content)
}

/// Title, introduction and content of every page but the home page.
#[component]
pub fn PageBody(title: String, introduction: Option<String>, children: Children) -> impl IntoView {
    view! {
        <div class="title wrap">
            <h1>{title}</h1>
            {introduction.map(|text| view! { <p>{text}</p> })}
        </div>
        <div class="page wrap">{children()}</div>
    }
}

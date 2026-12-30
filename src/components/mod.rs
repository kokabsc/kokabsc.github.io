//! Leptos components, rendered to HTML on the server. All content comes from
//! `crate::content`.

mod header;
mod home;
mod layout;
mod link;
mod people;
mod publications;
mod research;
mod software;

use leptos::prelude::*;

use crate::{Website, page::Page};
use layout::{Document, PageBody};

/// The page as an HTML document, or `None` if it has nothing to show.
pub fn render(website: &Website, page: Page) -> Option<String> {
    let site = &website.site;
    if !site.has(page) {
        return None;
    }
    let (title, introduction, content) = match page {
        Page::Home => {
            let content = view! { <home::Home site=site.clone() /> }.into_any();
            return Some(document(website, None, Some(page), content));
        }
        Page::Research => {
            let research = site.research.clone();
            let content = view! { <research::Areas areas=research.areas /> }.into_any();
            (research.title, research.introduction, content)
        }
        Page::People => {
            let people = site.people.clone();
            let content = view! {
                <people::PeopleGroup group=people.founders />
                <people::PeopleGroup group=people.members />
                <people::PeopleGroup group=people.past_members />
            }
            .into_any();
            (people.title, people.introduction, content)
        }
        Page::Software => {
            let software = site.software.clone();
            let content = view! { <software::Projects projects=software.projects /> }.into_any();
            (software.title, software.introduction, content)
        }
        Page::Publications => {
            let publications = site.publications.clone();
            let content = view! { <publications::Papers papers=publications.papers /> }.into_any();
            (publications.title, publications.introduction, content)
        }
    };
    let title = title.to_string();
    let introduction = introduction.map(|text| text.to_string());
    let body = view! {
        <PageBody title=title.clone() introduction=introduction>
            {content}
        </PageBody>
    }
    .into_any();
    Some(document(website, Some(title), Some(page), body))
}

pub fn render_not_found(website: &Website) -> String {
    let title = "Page not found".to_owned();
    let body = view! {
        <PageBody title=title.clone() introduction=None>
            <link::SiteLink label="Go to the home page".to_owned() href="/".to_owned() />
        </PageBody>
    }
    .into_any();
    document(website, Some(title), None, body)
}

fn document(website: &Website, title: Option<String>, page: Option<Page>, body: AnyView) -> String {
    let site = &website.site;
    let html = view! {
        <Document
            metadata=site.metadata.clone()
            collaboration=site.collaboration.clone()
            navigation=site.navigation.clone()
            style_url=website.style_url.clone()
            title=title
            page=page
        >
            {body}
        </Document>
    }
    .to_html();
    format!("<!DOCTYPE html>{html}")
}

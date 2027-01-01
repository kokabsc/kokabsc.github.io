use leptos::prelude::*;

use super::link::{LinkList, present};
use crate::content::{LogoFile, Project};

#[component]
pub fn Projects(projects: Vec<Project>) -> impl IntoView {
    view! {
        <ul class="projects">
            {projects
                .into_iter()
                .map(|project| view! { <ProjectEntry project=project /> })
                .collect_view()}
        </ul>
    }
}

#[component]
fn ProjectEntry(project: Project) -> impl IntoView {
    let name = project.name.to_string();
    let links = present([
        ("Repository", project.repository),
        ("Documentation", project.documentation),
        ("Website", project.website),
    ]);
    view! {
        <li>
            {project.logo.map(|logo| view! { <Logo light=logo dark=project.logo_dark /> })}
            <div>
                <h2>{name.clone()}</h2>
                <p>{project.description.to_string()}</p>
                <LinkList links=links about=name />
            </div>
        </li>
    }
}

/// Decorative, as the name is beside it. The stylesheet shows the one for the theme.
#[component]
fn Logo(light: LogoFile, dark: Option<LogoFile>) -> impl IntoView {
    let image = |class, logo: LogoFile| {
        view! { <img class=class src=format!("/logos/{logo}") alt="" /> }
    };
    match dark {
        Some(dark) => {
            view! { {image("logo on-light", light)} {image("logo on-dark", dark)} }.into_any()
        }
        None => image("logo", light).into_any(),
    }
}

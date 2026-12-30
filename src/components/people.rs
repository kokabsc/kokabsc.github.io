use leptos::prelude::*;

use super::link::{LinkList, labelled, present};
use crate::{
    content::{Group, Person},
    photos,
};

/// A titled group, with three people side by side.
#[component]
pub fn PeopleGroup(group: Group) -> impl IntoView {
    (!group.people.is_empty()).then(|| {
        view! {
            <section class="people">
                <h2>{group.title.to_string()}</h2>
                <ul>
                    {group
                        .people
                        .into_iter()
                        .map(|person| view! { <PersonProfile person=person /> })
                        .collect_view()}
                </ul>
            </section>
        }
    })
}

#[component]
fn PersonProfile(person: Person) -> impl IntoView {
    let name = person.name.to_string();
    let mut links = present([
        ("Website", person.website),
        ("GitHub", person.github),
        ("ORCID", person.orcid),
        ("Google Scholar", person.google_scholar),
    ]);
    links.extend(labelled(person.links));

    view! {
        <li>
            {match person.image {
                Some(image) => {
                    view! {
                        <img
                            class="portrait"
                            src=photos::url(&image)
                            width=photos::DISPLAY_SIZE
                            height=photos::DISPLAY_SIZE
                            alt=format!("Portrait of {name}")
                        />
                    }
                        .into_any()
                }
                None => {
                    view! {
                        <span class="portrait" aria-hidden="true">
                            {initials(&name)}
                        </span>
                    }
                        .into_any()
                }
            }}
            <div>
                <h3>{name.clone()}</h3>
                <LinkList links=links about=name.clone() />
            </div>
        </li>
    }
}

/// First letters of the first and last names, without titles such as "Dr.".
fn initials(name: &str) -> String {
    let mut letters = name
        .split_whitespace()
        .filter(|word| !word.ends_with('.'))
        .filter_map(|word| word.chars().next());
    letters
        .next()
        .into_iter()
        .chain(letters.next_back())
        .collect()
}

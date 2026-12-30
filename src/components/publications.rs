use leptos::prelude::*;

use super::link::{LinkList, present};
use crate::content::{Paper, Text};

/// Papers as citations. They arrive sorted, newest first.
#[component]
pub fn Papers(papers: Vec<Paper>) -> impl IntoView {
    view! {
        <ol class="papers">
            {papers.into_iter().map(|paper| view! { <Citation paper=paper /> }).collect_view()}
        </ol>
    }
}

#[component]
fn Citation(paper: Paper) -> impl IntoView {
    let title = paper.title.to_string();
    let links = present([
        ("arXiv", paper.arxiv),
        ("DOI", paper.doi),
        ("PDF", paper.pdf),
    ]);
    let venue = paper.venue.map(|venue| format!(", {venue}"));
    view! {
        <li>
            <p>
                {names(&paper.authors)} ", " <cite>{title.clone()}</cite> {venue}
                {format!(" ({}).", paper.date.year())}
            </p>
            <LinkList links=links about=title />
        </li>
    }
}

/// "A", "A and B", or "A, B, and C".
fn names(authors: &[Text]) -> String {
    match authors {
        [] => String::new(),
        [only] => only.to_string(),
        [first, second] => format!("{first} and {second}"),
        [others @ .., last] => {
            let others: Vec<&str> = others.iter().map(|name| &**name).collect();
            format!("{}, and {last}", others.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_names() {
        let authors = ["A", "B", "C"].map(|name| Text::try_from(name.to_owned()).unwrap());
        assert_eq!(names(&authors[..1]), "A");
        assert_eq!(names(&authors[..2]), "A and B");
        assert_eq!(names(&authors), "A, B, and C");
    }
}

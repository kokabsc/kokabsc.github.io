use leptos::prelude::*;

use crate::content::Area;

#[component]
pub fn Areas(areas: Vec<Area>) -> impl IntoView {
    view! {
        <ul class="areas">
            {areas
                .into_iter()
                .map(|area| {
                    view! {
                        <li>
                            // Decorative: the text says what the area is about.
                            <img src=format!("/research/{}", area.image) alt="" />
                            <h2>{area.title.to_string()}</h2>
                            {area.description.map(|text| view! { <p>{text.to_string()}</p> })}
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

use leptos::prelude::*;

use super::link::{LinkList, labelled};
use crate::{
    content::{Hero, Site, Waveform},
    waveform::{Chirp, HEIGHT, WIDTH},
};

/// Introduces the collaboration, above the gravitational wave of two black holes.
#[component]
pub fn Home(site: Site) -> impl IntoView {
    let Hero {
        introduction,
        links,
        waveform,
    } = site.hero.clone();
    view! {
        <div class="hero wrap">
            <h1>{site.collaboration.name.to_string()}</h1>
            <p>{introduction.to_string()}</p>
            <LinkList links=labelled(links).collect() />
        </div>
        {waveform.map(|waveform| view! { <WaveformFigure waveform=waveform /> })}
    }
}

#[component]
fn WaveformFigure(waveform: Waveform) -> impl IntoView {
    const COLORS: [&str; 4] = ["ember", "orange", "amber", "blue"];
    let chirp = Chirp::new(
        waveform.mass_1.0,
        waveform.mass_2.0,
        waveform.start_frequency.0,
    )?;
    Some(view! {
        <figure class="waveform wrap">
            <svg
                viewBox=format!("0 0 {WIDTH} {HEIGHT}")
                preserveAspectRatio="none"
                aria-hidden="true"
            >
                <defs>
                    <linearGradient
                        id="frequency"
                        gradientUnits="userSpaceOnUse"
                        x1="0"
                        x2=WIDTH.to_string()
                    >
                        {chirp
                            .frequency_steps(COLORS.len() as u32 - 1)
                            .into_iter()
                            .zip(COLORS)
                            .map(|(x, color)| {
                                view! {
                                    <stop
                                        offset=format!("{x:.4}")
                                        stop-color=format!("var(--wave-{color})")
                                    />
                                }
                            })
                            .collect_view()}
                    </linearGradient>
                </defs>
                <path d=chirp.path() stroke="url(#frequency)" />
            </svg>
            <ol class="axis" aria-hidden="true">
                {chirp
                    .ticks()
                    .into_iter()
                    .map(|(x, label)| {
                        view! { <li style=format!("left:{:.2}%", x * 100.0)>{label}</li> }
                    })
                    .collect_view()}
            </ol>
            <figcaption>
                <span>{waveform.caption.to_string()}</span>
                <span class="axis-label">{waveform.axis_label.to_string()}</span>
            </figcaption>
        </figure>
    })
}

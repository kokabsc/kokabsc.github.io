//! The Axum server.

use std::{env, sync::Arc};

use anyhow::{Context, Result};
use axum::{
    Router,
    extract::{Path, State},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use tokio::{net::TcpListener, task::spawn_blocking};
use tower_http::services::ServeDir;

use crate::{STATIC, Website, components, page::Page, photos};

const DEFAULT_ADDRESS: &str = "127.0.0.1:8080";

pub async fn serve(website: Website) -> Result<()> {
    let address = env::var("ADDRESS").unwrap_or_else(|_| DEFAULT_ADDRESS.to_owned());
    let listener = TcpListener::bind(&address)
        .await
        .with_context(|| format!("cannot listen on {address}"))?;
    println!("Serving the website at http://{address} (Ctrl+C to stop)");
    axum::serve(listener, router(Arc::new(website))).await?;
    Ok(())
}

fn router(website: Arc<Website>) -> Router {
    let not_found = get(not_found).with_state(website.clone());
    Page::ALL
        .into_iter()
        .fold(Router::new(), |router, page| {
            router.route(
                page.path(),
                get(move |State(website): State<Arc<Website>>| async move {
                    let website = current(website)?;
                    Ok::<_, ServerError>(match components::render(&website, page) {
                        Some(html) => Html(html).into_response(),
                        None => not_found_page(&website),
                    })
                }),
            )
        })
        .route("/photos/{file}", get(photo))
        .with_state(website)
        .fallback_service(ServeDir::new(STATIC).fallback(not_found))
}

/// The website to answer a request with. Debug builds read the content again each time,
/// so that edits show on refresh; release builds keep what they checked at startup.
fn current(website: Arc<Website>) -> Result<Arc<Website>> {
    if cfg!(debug_assertions) {
        Website::load().map(Arc::new)
    } else {
        Ok(website)
    }
}

async fn not_found(State(website): State<Arc<Website>>) -> Result<Response, ServerError> {
    Ok(not_found_page(&*current(website)?))
}

fn not_found_page(website: &Website) -> Response {
    let page = Html(components::render_not_found(website));
    (StatusCode::NOT_FOUND, page).into_response()
}

async fn photo(
    State(website): State<Arc<Website>>,
    Path(file): Path<String>,
) -> Result<Response, ServerError> {
    let website = current(website)?;
    let requested = format!("/photos/{file}");
    // Only photos named in the content are served, never other files.
    let Some(image) = website
        .site
        .photos()
        .find(|image| photos::url(image) == requested)
        .cloned()
    else {
        return Ok(not_found_page(&website));
    };
    let jpeg = spawn_blocking(move || photos::render(&image))
        .await
        .context("photo task failed")??;
    let headers = [
        (header::CONTENT_TYPE, "image/jpeg"),
        (header::CACHE_CONTROL, "public, max-age=3600"),
    ];
    Ok((headers, jpeg).into_response())
}

struct ServerError(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for ServerError {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        eprintln!("Error: {:?}", self.0);
        // Details help whoever is editing the content, and nobody else.
        let message = if cfg!(debug_assertions) {
            format!("{:?}", self.0)
        } else {
            "Internal server error".to_owned()
        };
        (StatusCode::INTERNAL_SERVER_ERROR, message).into_response()
    }
}

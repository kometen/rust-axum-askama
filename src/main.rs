use askama::Template;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::Router;
use axum::routing::get;
use log::warn;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    title: String,
}

async fn index() -> impl IntoResponse {
    let template = IndexTemplate { title: "minimalisten".into() };
    match template.render() {
        Ok(html) => Html(html).into_response(),
        Err(err) => {
            warn!("Template render error: {}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("web-server starting");
    let app = Router::new().route("/", get(index));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await?;
    axum::serve(listener, app).await?;
    Ok(())
}

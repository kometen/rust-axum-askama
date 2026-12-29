use askama::Template;
use axum::Router;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use std::env;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::{Level, info, warn};
use tracing_subscriber::EnvFilter;

#[derive(Template)]
#[template(path = "index.html")]
struct PageTemplate {
    title: String,
}

async fn index() -> impl IntoResponse {
    let template = PageTemplate {
        title: "minimalisten".into(),
    };
    render(template)
}

async fn page() -> impl IntoResponse {
    let template = PageTemplate {
        title: "ukjente stier".into(),
    };
    render(template)
}

fn render(template: PageTemplate) -> impl IntoResponse {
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
    // Initialize tracing with configured level
    let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "INFO".to_string());
    println!("Setting log level to: {log_level}");

    // Create a simple filter that enables the specified log level
    let filter_string = log_level.to_lowercase();
    let (filter, bad_log_level) = match EnvFilter::try_new(&filter_string) {
        Ok(filter) => (filter, false),
        Err(_) => (EnvFilter::new("info"), true),
    };

    tracing_subscriber::fmt().with_env_filter(filter).init();

    info!("Web-server starting up...");
    if bad_log_level {
        warn!("LOG_LEVEL={log_level} is not a valid log filter; using info");
    }

    // One INFO line per request, logged when the response is ready. The span carries
    // method and uri; it is at ERROR level so that it is also attached to errors
    // when LOG_LEVEL is warn or error.
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().level(Level::ERROR))
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    let app = Router::new()
        .route("/", get(index))
        .route("/{*all}", get(page))
        .layer(trace_layer);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    info!("Web-server started...");
    axum::serve(listener, app).await?;
    Ok(())
}

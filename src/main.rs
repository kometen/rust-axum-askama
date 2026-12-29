use askama::Template;
use axum::Router;
use axum::http::{Request, StatusCode};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use std::env;
use tower_http::request_id::{
    MakeRequestUuid, PropagateRequestIdLayer, RequestId, SetRequestIdLayer,
};
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::{Level, Span, error, error_span, info, warn};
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
            error!("Template render error: {}", err);
            (StatusCode::INTERNAL_SERVER_ERROR, "Template error").into_response()
        }
    }
}

/// Span attached to every log line of a request. It is at ERROR level so that it is
/// also present on errors when LOG_LEVEL is warn or error.
fn request_span<B>(request: &Request<B>) -> Span {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .and_then(|id| id.header_value().to_str().ok())
        .unwrap_or("unknown");
    error_span!(
        "request",
        method = %request.method(),
        uri = %request.uri(),
        version = ?request.version(),
        request_id,
    )
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing with configured level
    let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "INFO".to_string());

    // Create a simple filter that enables the specified log level
    let filter_string = log_level.to_lowercase();
    let (filter, bad_log_level) = match EnvFilter::try_new(&filter_string) {
        Ok(filter) => (filter, false),
        Err(_) => (EnvFilter::new("info"), true),
    };

    // One JSON object per line, with the event fields at the top level
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_span_list(false)
        .with_env_filter(filter)
        .init();

    info!(log_level, "Web-server starting up...");
    if bad_log_level {
        warn!("LOG_LEVEL={log_level} is not a valid log filter; using info");
    }

    // One INFO line per request, logged when the response is ready
    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(request_span)
        .on_response(DefaultOnResponse::new().level(Level::INFO));

    let app = Router::new()
        .route("/", get(index))
        .route("/{*all}", get(page))
        // The last layer added runs first: set the id, then trace, then copy the id
        // to the response
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(trace_layer)
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await?;
    info!("Web-server started...");
    axum::serve(listener, app).await?;
    Ok(())
}

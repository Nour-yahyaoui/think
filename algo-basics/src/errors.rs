use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use crate::views::components::asset;

/// Uniform server error: logged in full, shown to the user as an honest 500 page
/// (never a raw panic or a silent failure).
pub struct AppError(pub String);

impl AppError {
    pub fn new(msg: impl Into<String>) -> Self {
        let msg = msg.into();
        tracing::error!("server error: {msg}");
        Self(msg)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let css = asset("/static/css/app.css");
        let body = format!(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1"><title>Something broke — Algo Basics</title>
<link rel="stylesheet" href="{css}"></head>
<body class="centered-page"><main class="card error-card" role="alert">
<h1>Something broke on our side</h1>
<p class="muted">Nothing was lost — this is a demo server hiccup, not your fault. Try again, and if it keeps happening check the server logs.</p>
<p><a class="btn btn-primary" href="/">Back to safety</a></p>
</main></body></html>"#
        );
        (StatusCode::INTERNAL_SERVER_ERROR, Html(body)).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        AppError::new(format!("database error: {e}"))
    }
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        AppError::new(format!("http client error: {e}"))
    }
}

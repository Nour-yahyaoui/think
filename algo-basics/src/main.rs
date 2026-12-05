mod auth;
mod config;
mod errors;
mod middleware;
mod state;
mod views;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::middleware as axum_mw;
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use axum::Router;
use tower_http::services::ServeDir;
use tracing_subscriber::EnvFilter;

use crate::middleware::{is_authed, CurrentUser};
use crate::state::AppState;
use crate::views::{layout, pages};

/// `/` → /app when signed in, else /login.
async fn root(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if is_authed(&state, &headers).await {
        Redirect::to("/app").into_response()
    } else {
        Redirect::to("/login").into_response()
    }
}

async fn dashboard(
    State(state): State<AppState>,
    CurrentUser(user): CurrentUser,
) -> Result<Html<String>, crate::errors::AppError> {
    Ok(Html(pages::dashboard_page(&user, state.db_connected())))
}

async fn not_found() -> Response {
    (StatusCode::NOT_FOUND, Html(layout::not_found_page())).into_response()
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn")),
        )
        .init();

    let config = config::Config::from_env();

    let migrations_dir =
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/migrations"));

    // NeonDB: connect + migrate when DATABASE_URL exists; otherwise run in
    // local demo mode (memory sessions) — the server never refuses to boot
    // just because the database isn't wired yet.
    let db = match &config.database_url {
        Some(url) => match sqlx::postgres::PgPoolOptions::new()
            .max_connections(5)
            .connect(url)
            .await
        {
            Ok(pool) => match sqlx::migrate::Migrator::new(&migrations_dir).await {
                Ok(migrator) => match migrator.run(&pool).await {
                    Ok(()) => {
                        tracing::info!("Neon Postgres connected — migrations applied");
                        Some(pool)
                    }
                    Err(e) => {
                        tracing::error!("migrations failed: {e}");
                        None
                    }
                },
                Err(e) => {
                    tracing::error!("could not load migrations: {e}");
                    None
                }
            },
            Err(e) => {
                tracing::error!("DATABASE_URL is set but the connection failed: {e}");
                tracing::error!("continuing in local demo mode (memory sessions)");
                None
            }
        },
        None => {
            tracing::warn!("DATABASE_URL not set — local demo mode: sessions in memory, demo user only");
            None
        }
    };

    let state = AppState::new(config, db);

    let static_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("static");

    let app = Router::new()
        .route("/", get(root))
        .route("/app", get(dashboard))
        .merge(auth::router())
        .nest_service("/static", ServeDir::new(static_dir))
        .fallback(not_found)
        .layer(axum_mw::from_fn(middleware::security_headers))
        .with_state(state.clone());

    let addr = format!("{}:{}", state.config.host, state.config.port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|e| panic!("cannot bind {addr}: {e}"));

    tracing::info!("Algo Basics listening on http://{addr}");
    tracing::info!(
        db = state.db.is_some(),
        google = state.config.google.is_some(),
        github = state.config.github.is_some(),
        "startup summary"
    );
    tracing::info!("open the app → sign in with the demo user (OAuth buttons need .env keys)");

    axum::serve(listener, app).await.unwrap();
}

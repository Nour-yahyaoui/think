use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::http::{header, HeaderMap, HeaderValue};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::Router;
use serde_json::Value;

use crate::config::OAuthCreds;
use crate::errors::AppError;
use crate::middleware::is_authed;
use crate::state::AppState;
use crate::views::pages;
use sessions::UserCtx;

pub mod sessions;

pub const SESSION_COOKIE: &str = "ab_sid";
pub const OAUTH_STATE_COOKIE: &str = "ab_ostate";

/// Which identity provider a login button uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Google,
    GitHub,
}

impl Provider {
    pub fn key(self) -> &'static str {
        match self {
            Provider::Google => "google",
            Provider::GitHub => "github",
        }
    }

    pub fn display(self) -> &'static str {
        match self {
            Provider::Google => "Google",
            Provider::GitHub => "GitHub",
        }
    }

    fn authorize_url(self) -> &'static str {
        match self {
            Provider::Google => "https://accounts.google.com/o/oauth2/v2/auth",
            Provider::GitHub => "https://github.com/login/oauth/authorize",
        }
    }

    fn token_url(self) -> &'static str {
        match self {
            Provider::Google => "https://oauth2.googleapis.com/token",
            Provider::GitHub => "https://github.com/login/oauth/access_token",
        }
    }

    fn scope(self) -> &'static str {
        match self {
            Provider::Google => "openid email profile",
            Provider::GitHub => "read:user user:email",
        }
    }

    fn creds(self, cfg: &crate::config::Config) -> Option<&OAuthCreds> {
        match self {
            Provider::Google => cfg.google.as_ref(),
            Provider::GitHub => cfg.github.as_ref(),
        }
    }
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/login", get(login))
        .route("/auth/demo", post(demo_login))
        .route("/auth/google", get(oauth_start_google))
        .route("/auth/github", get(oauth_start_github))
        .route("/auth/callback/google", get(oauth_callback_google))
        .route("/auth/callback/github", get(oauth_callback_github))
        .route("/logout", post(logout))
}

// ── cookie helpers ──────────────────────────────────────────────────────────

pub fn session_cookie(token: &str, ttl_secs: i64, secure: bool) -> HeaderValue {
    let secure_flag = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={ttl_secs}{secure_flag}"
    ))
    .expect("session cookie value")
}

pub fn clear_cookie(name: &str, secure: bool) -> HeaderValue {
    let secure_flag = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{name}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure_flag}"
    ))
    .expect("clear cookie value")
}

fn state_cookie(state_token: &str, secure: bool) -> HeaderValue {
    let secure_flag = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{OAUTH_STATE_COOKIE}={state_token}; Path=/auth; HttpOnly; SameSite=Lax; Max-Age=600{secure_flag}"
    ))
    .expect("oauth state cookie value")
}

pub fn read_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let raw = headers.get(header::COOKIE)?.to_str().ok()?;
    for pair in raw.split(';') {
        let mut parts = pair.trim().splitn(2, '=');
        if parts.next()? == name {
            return parts.next().map(|v| v.to_string());
        }
    }
    None
}

fn urlenc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Public base URL for OAuth redirect URIs: PUBLIC_BASE_URL wins;
/// otherwise derive scheme (x-forwarded-proto, then http) + Host header.
fn base_url(cfg: &crate::config::Config, headers: &HeaderMap) -> String {
    if let Some(b) = &cfg.public_base_url {
        return b.trim_end_matches('/').to_string();
    }
    let proto = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("http");
    let host = headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost:3000");
    format!("{proto}://{host}")
}

/// Removes invisible bidi control characters (U+202A–U+202E, U+2066–U+2069)
/// from provider profile strings before they reach rendered HTML — the
/// server-side twin of bidi-kit's `stripBidiControls()`.
fn strip_bidi_controls(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(*c as u32, 0x202A..=0x202E | 0x2066..=0x2069))
        .collect()
}

// ── handlers ────────────────────────────────────────────────────────────────

async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if is_authed(&state, &headers).await {
        return Redirect::to("/app").into_response();
    }
    let error = q.get("error").map(|e| match e.as_str() {
        "not_configured" => "That provider isn't configured on this server yet — add its client keys in .env, or continue with the demo user.".to_string(),
        "oauth_state" => "Sign-in expired (state mismatch). Please try again — nothing was shared.".to_string(),
        "oauth_failed" => "The provider didn't complete sign-in (maybe you cancelled, or the app keys changed). Please try again.".to_string(),
        "db_write" => "Sign-in worked, but writing to the database failed — check DATABASE_URL and that migrations ran.".to_string(),
        other => format!("Sign-in didn't complete (code: {other}). Please try again."),
    });
    let html = pages::login_page(&state.config, error.as_deref());
    Html(html).into_response()
}

async fn demo_login(State(state): State<AppState>) -> Result<Response, AppError> {
    let mut user = UserCtx {
        id: None,
        provider: "demo".into(),
        provider_id: "demo".into(),
        name: "Demo User".into(),
        email: None,
        avatar: None,
        demo: true,
    };
    if let Some(pool) = &state.db {
        user.id = Some(sessions::upsert_user(pool, &user).await?);
    }
    let token = sessions::create(&state, &user).await?;
    let mut res = Redirect::to("/app").into_response();
    res.headers_mut().append(
        header::SET_COOKIE,
        session_cookie(&token, state.config.session_ttl_secs, state.config.cookie_secure),
    );
    tracing::info!("demo session created");
    Ok(res)
}

async fn oauth_start(State(state): State<AppState>, headers: HeaderMap, provider: Provider) -> Response {
    let Some(creds) = provider.creds(&state.config) else {
        return Redirect::to("/login?error=not_configured").into_response();
    };
    let state_token = uuid::Uuid::new_v4().simple().to_string();
    let redirect_uri =
        format!("{}/auth/callback/{}", base_url(&state.config, &headers), provider.key());
    let url = format!(
        "{}?client_id={}&redirect_uri={}&response_type=code&scope={}&state={}",
        provider.authorize_url(),
        urlenc(&creds.client_id),
        urlenc(&redirect_uri),
        urlenc(provider.scope()),
        urlenc(&state_token),
    );
    let mut res = Redirect::to(&url).into_response();
    res.headers_mut().append(
        header::SET_COOKIE,
        state_cookie(&state_token, state.config.cookie_secure),
    );
    res
}

async fn oauth_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
    provider: Provider,
) -> Result<Response, AppError> {
    // Provider signalled an error (user cancelled, app misconfigured) → honest redirect.
    if q.contains_key("error") {
        return Ok(Redirect::to("/login?error=oauth_failed").into_response());
    }
    let (Some(code), Some(sent_state)) = (q.get("code").cloned(), q.get("state").cloned()) else {
        return Ok(Redirect::to("/login?error=oauth_failed").into_response());
    };
    let Some(expected_state) = read_cookie(&headers, OAUTH_STATE_COOKIE) else {
        return Ok(Redirect::to("/login?error=oauth_state").into_response());
    };
    if sent_state != expected_state {
        return Ok(Redirect::to("/login?error=oauth_state").into_response());
    }
    let Some(creds) = provider.creds(&state.config) else {
        return Ok(Redirect::to("/login?error=not_configured").into_response());
    };

    let redirect_uri =
        format!("{}/auth/callback/{}", base_url(&state.config, &headers), provider.key());
    let token_res = state
        .http
        .post(provider.token_url())
        .header(header::ACCEPT, "application/json")
        .form(&[
            ("code", code.as_str()),
            ("client_id", creds.client_id.as_str()),
            ("client_secret", creds.client_secret.as_str()),
            ("redirect_uri", redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await?;
    let token_json: Value = token_res.json().await?;
    let Some(access_token) = token_json["access_token"].as_str().map(str::to_string) else {
        tracing::warn!(provider = provider.key(), "oauth token exchange returned no access_token");
        return Ok(Redirect::to("/login?error=oauth_failed").into_response());
    };

    let user = match provider {
        Provider::Google => {
            let prof: Value = state
                .http
                .get("https://openidconnect.googleapis.com/v1/userinfo")
                .bearer_auth(&access_token)
                .send()
                .await?
                .json()
                .await?;
            UserCtx {
                id: None,
                provider: "google".into(),
                provider_id: prof["sub"].as_str().unwrap_or_default().to_string(),
                name: strip_bidi_controls(prof["name"].as_str().unwrap_or("Google user"))
                    .trim()
                    .to_string(),
                email: prof["email"].as_str().map(strip_bidi_controls),
                avatar: prof["picture"].as_str().map(str::to_string),
                demo: false,
            }
        }
        Provider::GitHub => {
            let prof: Value = state
                .http
                .get("https://api.github.com/user")
                .bearer_auth(&access_token)
                .send()
                .await?
                .json()
                .await?;
            let login = prof["login"].as_str().unwrap_or("github user").to_string();
            UserCtx {
                id: None,
                provider: "github".into(),
                provider_id: prof["id"].as_u64().map(|v| v.to_string()).unwrap_or_default(),
                name: strip_bidi_controls(prof["name"].as_str().unwrap_or(&login))
                    .trim()
                    .to_string(),
                email: prof["email"].as_str().map(strip_bidi_controls),
                avatar: prof["avatar_url"].as_str().map(str::to_string),
                demo: false,
            }
        }
    };
    if user.provider_id.is_empty() {
        return Ok(Redirect::to("/login?error=oauth_failed").into_response());
    }

    let session_user = match &state.db {
        Some(pool) => {
            let mut db_user = user.clone();
            db_user.id = Some(sessions::upsert_user(pool, &db_user).await?);
            db_user
        }
        None => user,
    };

    let token = sessions::create(&state, &session_user).await?;
    let mut res = Redirect::to("/app").into_response();
    res.headers_mut().append(
        header::SET_COOKIE,
        session_cookie(&token, state.config.session_ttl_secs, state.config.cookie_secure),
    );
    res.headers_mut().append(
        header::SET_COOKIE,
        clear_cookie(OAUTH_STATE_COOKIE, state.config.cookie_secure),
    );
    Ok(res)
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(token) = read_cookie(&headers, SESSION_COOKIE) {
        sessions::delete(&state, &token).await;
    }
    let mut res = Redirect::to("/login").into_response();
    res.headers_mut().append(
        header::SET_COOKIE,
        clear_cookie(SESSION_COOKIE, state.config.cookie_secure),
    );
    res
}

// Thin per-provider wrappers (axum handlers can't carry extra arguments).

async fn oauth_start_google(State(state): State<AppState>, headers: HeaderMap) -> Response {
    oauth_start(State(state), headers, Provider::Google).await
}

async fn oauth_start_github(State(state): State<AppState>, headers: HeaderMap) -> Response {
    oauth_start(State(state), headers, Provider::GitHub).await
}

async fn oauth_callback_google(
    state: State<AppState>,
    headers: HeaderMap,
    q: Query<HashMap<String, String>>,
) -> Result<Response, AppError> {
    oauth_callback(state, headers, q, Provider::Google).await
}

async fn oauth_callback_github(
    state: State<AppState>,
    headers: HeaderMap,
    q: Query<HashMap<String, String>>,
) -> Result<Response, AppError> {
    oauth_callback(state, headers, q, Provider::GitHub).await
}

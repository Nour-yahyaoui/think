use std::collections::HashMap;

use sha2::{Digest, Sha256};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use crate::errors::AppError;
use crate::state::{AppState, MemSession};

/// Everything the UI needs to know about the signed-in person.
#[derive(Clone, Debug)]
pub struct UserCtx {
    pub id: Option<i64>,
    pub provider: String, // "demo" | "google" | "github"
    pub provider_id: String,
    pub name: String,
    pub email: Option<String>,
    pub avatar: Option<String>,
    pub demo: bool,
}

pub fn new_token() -> String {
    Uuid::new_v4().simple().to_string()
}

/// Only the SHA-256 of the session token is persisted — a stolen database
/// copy cannot be replayed as a valid cookie.
pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn prune_memory(map: &mut HashMap<String, MemSession>) {
    let now = OffsetDateTime::now_utc();
    map.retain(|_, s| s.expires_at > now);
}

/// Create a session for `user` and return the raw cookie token.
pub async fn create(state: &AppState, user: &UserCtx) -> Result<String, AppError> {
    let token = new_token();
    let hash = hash_token(&token);
    let expires_at = OffsetDateTime::now_utc() + Duration::seconds(state.config.session_ttl_secs);

    match &state.db {
        Some(pool) => {
            let user_id = user.id.ok_or_else(|| {
                AppError::new("internal: database session requires a persisted user id")
            })?;
            sqlx::query("INSERT INTO sessions (token_hash, user_id, expires_at) VALUES ($1, $2, $3)")
                .bind(&hash)
                .bind(user_id)
                .bind(expires_at)
                .execute(pool)
                .await?;
        }
        None => {
            let mut map = state.memory_sessions.lock().expect("memory sessions lock");
            prune_memory(&mut map);
            map.insert(hash, MemSession { user: user.clone(), expires_at });
        }
    }
    Ok(token)
}

/// Resolve a cookie token to its user, if the session is alive.
pub async fn lookup(state: &AppState, token: &str) -> Option<UserCtx> {
    let hash = hash_token(token);
    match &state.db {
        Some(pool) => {
            let row = match sqlx::query_as::<
                _,
                (i64, String, String, String, Option<String>, Option<String>),
            >(
                "SELECT u.id, u.provider, u.provider_id, u.name, u.email, u.avatar_url \
                 FROM sessions s JOIN users u ON u.id = s.user_id \
                 WHERE s.token_hash = $1 AND s.expires_at > now()",
            )
            .bind(&hash)
            .fetch_optional(pool)
            .await
            {
                Ok(Some(row)) => row,
                Ok(None) => return None,
                Err(e) => {
                    tracing::warn!("session lookup failed: {e}");
                    return None;
                }
            };

            let is_demo = row.1 == "demo";
            Some(UserCtx {
                id: Some(row.0),
                provider: row.1,
                provider_id: row.2,
                name: row.3,
                email: row.4,
                avatar: row.5,
                demo: is_demo,
            })
        }
        None => {
            let mut map = state.memory_sessions.lock().expect("memory sessions lock");
            prune_memory(&mut map);
            map.get(&hash).map(|s| s.user.clone())
        }
    }
}

/// Delete a session (logout). Missing session is not an error.
pub async fn delete(state: &AppState, token: &str) {
    let hash = hash_token(token);
    match &state.db {
        Some(pool) => {
            let _ = sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
                .bind(&hash)
                .execute(pool)
                .await;
        }
        None => {
            let mut map = state.memory_sessions.lock().expect("memory sessions lock");
            map.remove(&hash);
        }
    }
}

/// Insert or refresh a user row from an OAuth profile (or the demo user).
/// Returns the database id.
pub async fn upsert_user(pool: &sqlx::PgPool, user: &UserCtx) -> Result<i64, AppError> {
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO users (provider, provider_id, name, email, avatar_url) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (provider, provider_id) DO UPDATE \
             SET name = EXCLUDED.name, email = EXCLUDED.email, \
                 avatar_url = EXCLUDED.avatar_url, last_login_at = now() \
         RETURNING id",
    )
    .bind(&user.provider)
    .bind(&user.provider_id)
    .bind(&user.name)
    .bind(&user.email)
    .bind(&user.avatar)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

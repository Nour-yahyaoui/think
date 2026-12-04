use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use time::OffsetDateTime;

use crate::auth::sessions::UserCtx;
use crate::config::Config;

/// In-memory session record — used only when no database is configured (local demo mode).
#[derive(Clone, Debug)]
pub struct MemSession {
    pub user: UserCtx,
    pub expires_at: OffsetDateTime,
}

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    /// NeonDB pool. `None` ⇒ local demo mode (memory sessions).
    pub db: Option<sqlx::PgPool>,
    /// Memory sessions: keyed by token hash, never by raw token.
    pub memory_sessions: Arc<Mutex<HashMap<String, MemSession>>>,
    /// Shared HTTP client for OAuth token/profile exchanges.
    pub http: reqwest::Client,
}

impl AppState {
    pub fn new(config: Config, db: Option<sqlx::PgPool>) -> Self {
        Self {
            config,
            db,
            memory_sessions: Arc::new(Mutex::new(HashMap::new())),
            http: reqwest::Client::builder()
                .user_agent(concat!("algo-basics/", env!("CARGO_PKG_VERSION")))
                .build()
                .expect("reqwest client"),
        }
    }

    pub fn db_connected(&self) -> bool {
        self.db.is_some()
    }
}

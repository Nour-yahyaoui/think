use std::env;

#[derive(Clone, Debug)]
pub struct OAuthCreds {
    pub client_id: String,
    pub client_secret: String,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: Option<String>,
    pub google: Option<OAuthCreds>,
    pub github: Option<OAuthCreds>,
    /// Explicit public base URL for OAuth redirect URIs; derived from request headers when None.
    pub public_base_url: Option<String>,
    pub session_ttl_secs: i64,
    pub cookie_secure: bool,
}

fn env_nonempty(key: &str) -> Option<String> {
    match env::var(key) {
        Ok(v) if !v.trim().is_empty() => Some(v.trim().to_string()),
        _ => None,
    }
}

fn creds(id_key: &str, secret_key: &str) -> Option<OAuthCreds> {
    // Both halves must be present — never enable a provider with a half-config.
    match (env_nonempty(id_key), env_nonempty(secret_key)) {
        (Some(client_id), Some(client_secret)) => Some(OAuthCreds { client_id, client_secret }),
        _ => None,
    }
}

impl Config {
    pub fn from_env() -> Self {
        let ttl_days: i64 = env_nonempty("SESSION_TTL_DAYS")
            .and_then(|v| v.parse().ok())
            .unwrap_or(7);
        Self {
            host: env_nonempty("HOST").unwrap_or_else(|| "0.0.0.0".into()),
            port: env_nonempty("PORT").and_then(|v| v.parse().ok()).unwrap_or(3000),
            database_url: env_nonempty("DATABASE_URL"),
            google: creds("GOOGLE_CLIENT_ID", "GOOGLE_CLIENT_SECRET"),
            github: creds("GITHUB_CLIENT_ID", "GITHUB_CLIENT_SECRET"),
            public_base_url: env_nonempty("PUBLIC_BASE_URL"),
            session_ttl_secs: ttl_days * 86_400,
            cookie_secure: true,
        }
    }
}

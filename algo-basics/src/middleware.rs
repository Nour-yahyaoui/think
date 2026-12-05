use axum::extract::FromRequestParts;
use axum::extract::Request;
use axum::http::header;
use axum::middleware::Next;
use axum::response::{Redirect, Response};

use crate::auth::sessions::UserCtx;
use crate::state::AppState;

/// Small, honest security-header pass. Demo scope, but the basics a senior
/// engineer ships by reflex: nosniff, no framing, no leaking referrers.
pub async fn security_headers(req: Request, next: Next) -> Response {
    let mut res = next.run(req).await;
    let headers = res.headers_mut();
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, header::HeaderValue::from_static("nosniff"));
    headers.insert(header::X_FRAME_OPTIONS, header::HeaderValue::from_static("DENY"));
    headers.insert(header::REFERRER_POLICY, header::HeaderValue::from_static("same-origin"));
    res
}

/// Extractor for pages that require a signed-in user.
/// No valid session ⇒ redirect to /login (never a bare 401 the user can't act on).
pub struct CurrentUser(pub UserCtx);

impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = Redirect;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = crate::auth::read_cookie(&parts.headers, crate::auth::SESSION_COOKIE)
            .ok_or_else(|| Redirect::to("/login"))?;
        let user = crate::auth::sessions::lookup(state, &token)
            .await
            .ok_or_else(|| Redirect::to("/login"))?;
        Ok(CurrentUser(user))
    }
}

/// Convenience for handlers that only need to *know* whether the visitor is authed.
pub async fn is_authed(state: &AppState, headers: &axum::http::HeaderMap) -> bool {
    match crate::auth::read_cookie(headers, crate::auth::SESSION_COOKIE) {
        Some(token) => crate::auth::sessions::lookup(state, &token).await.is_some(),
        None => false,
    }
}

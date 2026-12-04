use crate::auth::sessions::UserCtx;
use crate::config::Config;
use crate::views::components::{
    esc, github_logo, google_logo, i_graduation_cap, i_sparkles, provider_badge,
};
use crate::views::layout::{app_shell, public_shell, Nav};

/// Sign-in page. OAuth buttons render honestly: enabled only when their
/// client keys are configured, with a note explaining what's missing.
pub fn login_page(cfg: &Config, error: Option<&str>) -> String {
    let error_banner = error.map(|msg| {
        format!(r#"<p class="alert" role="alert">{}</p>"#, esc(msg))
    }).unwrap_or_default();

    let google_btn = if cfg.google.is_some() {
        format!(
            r#"<a class="btn btn-oauth" href="/auth/google">{logo}<span>Continue with Google</span></a>"#,
            logo = google_logo()
        )
    } else {
        format!(
            r#"<button class="btn btn-oauth" type="button" disabled title="Add GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET in .env to enable">{logo}<span>Continue with Google</span></button>"#,
            logo = google_logo()
        )
    };

    let github_btn = if cfg.github.is_some() {
        format!(
            r#"<a class="btn btn-oauth" href="/auth/github">{logo}<span>Continue with GitHub</span></a>"#,
            logo = github_logo()
        )
    } else {
        format!(
            r#"<button class="btn btn-oauth" type="button" disabled title="Add GITHUB_CLIENT_ID and GITHUB_CLIENT_SECRET in .env to enable">{logo}<span>Continue with GitHub</span></button>"#,
            logo = github_logo()
        )
    };

    let any_oauth = cfg.google.is_some() || cfg.github.is_some();
    let oauth_hint = if any_oauth {
        String::new()
    } else {
        r#"<p class="oauth-hint">Both providers are disabled for now — no keys are configured on this server. The demo user below works right away; add keys in <code>.env</code> to enable the real buttons.</p>"#.to_string()
    };

    let content = format!(
        r#"<main class="login-wrap" id="main">
  <section class="card login-card" aria-labelledby="login-title">
    <div class="login-mark">{mark}</div>
    <h1 id="login-title">Algo Basics</h1>
    <p class="tagline">Learn the basics of algorithms — free, forever.</p>
    {error_banner}
    <div class="login-actions">
      {google_btn}
      {github_btn}
      <div class="divider" role="separator"><span>or</span></div>
      <form method="post" action="/auth/demo">
        <button class="btn btn-primary btn-block" type="submit">Try the demo user</button>
      </form>
    </div>
    {oauth_hint}
    <p class="login-note">No paid plans, ever. The demo session lives only on this server.</p>
  </section>
</main>"#,
        mark = i_graduation_cap(),
        error_banner = error_banner,
        google_btn = google_btn,
        github_btn = github_btn,
        oauth_hint = oauth_hint,
    );
    public_shell("Sign in — Algo Basics", &content)
}

/// The dashboard — intentionally empty in this demo, with an honest empty
/// state that says what will land here (the basics of algorithms) and when.
pub fn dashboard_page(user: &UserCtx, db_connected: bool) -> String {
    let first_name = user.name.split_whitespace().next().unwrap_or(&user.name);
    let content = format!(
        r#"<section class="page-head">
  <h1>Welcome, {first}</h1>
  <p class="muted">Signed in via {badge}. Everything here stays free.</p>
</section>

<section class="card empty-card" role="status">
  {sparkles}
  <h2>Your dashboard is empty — by design</h2>
  <p class="muted">This demo ships the shell only. The first real lessons — the basics of algorithms — land here next, at no cost:</p>
  <ol class="steps">
    <li>
      <span class="step-chip" aria-hidden="true">1</span>
      <div><strong>What an algorithm actually is</strong><small>Step-by-step thinking, in plain words.</small></div>
    </li>
    <li>
      <span class="step-chip" aria-hidden="true">2</span>
      <div><strong>Big-O in plain words</strong><small>Why some code slows down when it grows.</small></div>
    </li>
    <li>
      <span class="step-chip" aria-hidden="true">3</span>
      <div><strong>Your first sorting walk-through</strong><small>Watch a small list get sorted, one step at a time.</small></div>
    </li>
  </ol>
  <p class="empty-foot">Nothing is behind a paywall — continue with Google, GitHub, or the demo user and you see everything.</p>
</section>"#,
        first = esc(first_name),
        badge = provider_badge(&user.provider),
        sparkles = i_sparkles(),
    );
    app_shell(
        "Dashboard — Algo Basics",
        user,
        Nav::Dashboard,
        db_connected,
        &content,
    )
}

use crate::auth::sessions::UserCtx;
use crate::views::components::{
    asset, avatar, brand_logo, esc, i_binary, i_book_open, i_chevrons_left, i_house, i_log_out,
    i_moon, i_power, i_sun, provider_badge,
};

/// Which nav item is the current page.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Nav {
    Dashboard,
    Lessons,
    Playground,
}

/// Sets the theme before first paint from localStorage (default: light) —
/// no flash of the wrong theme. Also restores the collapsed sidebar state.
const THEME_BOOT: &str = r#"<script>(function(){try{var t=localStorage.getItem("ab-theme");document.documentElement.dataset.theme=(t==="dark"||t==="light")?t:"light";if(localStorage.getItem("ab-sidebar")==="collapsed")document.documentElement.dataset.sidebar="collapsed";}catch(e){}})();</script>"#;

fn head(title: &str) -> String {
    let favicon = asset("/static/img/logo-96.png");
    let touch_icon = asset("/static/img/logo-192.png");
    let css = asset("/static/css/app.css");
    let bidi_js = asset("/static/js/bidi-kit.global.js");
    let app_js = asset("/static/js/app.js");
    format!(
        r#"<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<meta name="color-scheme" content="light dark">
<title>{title}</title>
<link rel="icon" type="image/png" href="{favicon}">
<link rel="apple-touch-icon" href="{touch_icon}">
<link rel="stylesheet" href="{css}">
{THEME_BOOT}
<script src="{bidi_js}" defer></script>
<script src="{app_js}" defer></script>
</head>"#,
        title = esc(title),
        THEME_BOOT = THEME_BOOT,
        favicon = favicon,
        touch_icon = touch_icon,
        css = css,
        bidi_js = bidi_js,
        app_js = app_js,
    )
}

/// Shell for pages before sign-in (login, and nothing else in this demo).
pub fn public_shell(title: &str, content: &str) -> String {
    format!(
        r##"<!doctype html>
<html lang="en" data-theme="light">
{head}
<body class="public-body">
<a class="skip-link" href="#main">Skip to content</a>
{content}
</body>
</html>"##,
        head = head(title),
        content = content,
    )
}

fn nav_link(active: Nav, target: Nav, href: &str, icon: &str, label: &str, soon: bool, desktop: bool) -> String {
    let is_active = active == target && !soon;
    let cls = if is_active { "nav-item active" } else { "nav-item" };
    let label_html = if desktop {
        format!(r#"<span class="label hide-collapsed">{label}</span>"#)
    } else {
        format!(r#"<span class="label">{label}</span>"#)
    };
    let soon_html = if soon && desktop {
        crate::views::components::soon_pill().to_string()
    } else if soon {
        crate::views::components::soon_pill().to_string()
    } else {
        String::new()
    };
    if soon {
        format!(
            r#"<button class="{cls}" type="button" disabled title="Coming soon — the basics of algorithms are the first content">{icon}{label_html}{soon_html}</button>"#
        )
    } else {
        let aria = if is_active { r#" aria-current="page""# } else { "" };
        format!(r#"<a class="{cls}" href="{href}"{aria}>{icon}{label_html}{soon_html}</a>"#)
    }
}

fn sidebar(user: &UserCtx, active: Nav, db_connected: bool) -> String {
    let db = if db_connected {
        r#"<span class="dot dot-ok"></span><span>Neon connected</span>"#
    } else {
        r#"<span class="dot dot-off"></span><span>Local mode — no DB</span>"#
    };
    format!(
        r#"<aside class="sidebar" id="sidebar" aria-label="Primary">
  <div class="sidebar-head">
    <a class="brand" href="/app" aria-label="Algo Basics">{logo}<span class="brand-name hide-collapsed">Algo Basics</span></a>
    <button class="icon-btn collapse-btn" type="button" data-action="toggle-sidebar" aria-expanded="true" aria-controls="sidebar" title="Collapse or expand the sidebar">{i_chev}</button>
  </div>
  <nav class="sidebar-nav">
    {nav_dash}
    {nav_lessons}
    {nav_play}
  </nav>
  <div class="sidebar-foot">
    <button class="icon-btn theme-btn" type="button" data-action="toggle-theme" title="Switch between light and dark">
      {i_sun}{i_moon}
      <span class="visually-hidden">Toggle theme</span>
    </button>
    <div class="dbchip hide-collapsed" data-dbchip>{db}</div>
    <div class="usercard">
      {avatar_html}
      <span class="usercard-text hide-collapsed">
        <span class="user-name">{name}</span>
        {badge}
      </span>
      <form method="post" action="/logout" class="logout-form">
        <button class="icon-btn" type="submit" title="Sign out">{i_power}<span class="visually-hidden">Sign out</span></button>
      </form>
    </div>
  </div>
</aside>"#,
        logo = brand_logo(),
        i_chev = i_chevrons_left(),
        nav_dash = nav_link(active, Nav::Dashboard, "/app", &i_house(), "Dashboard", false, true),
        nav_lessons = nav_link(active, Nav::Lessons, "#", &i_book_open(), "Lessons", true, true),
        nav_play = nav_link(active, Nav::Playground, "#", &i_binary(), "Playground", true, true),
        i_sun = i_sun(),
        i_moon = i_moon(),
        db = db,
        avatar_html = avatar(&user.name, user.avatar.as_deref()),
        name = esc(&user.name),
        badge = provider_badge(&user.provider),
        i_power = i_power(),
    )
}

fn topbar() -> String {
    format!(
        r#"<header class="topbar">
  <a class="brand" href="/app" aria-label="Algo Basics">{logo}<span class="brand-name">Algo Basics</span></a>
  <button class="icon-btn" type="button" data-action="toggle-theme" title="Switch between light and dark">
    {i_sun}{i_moon}
    <span class="visually-hidden">Toggle theme</span>
  </button>
</header>"#,
        logo = brand_logo(),
        i_sun = i_sun(),
        i_moon = i_moon(),
    )
}

fn bottomnav(active: Nav) -> String {
    format!(
        r#"<nav class="bottomnav" aria-label="Primary">
  {home}
  {lessons}
  <form method="post" action="/logout" class="bn-form">
    <button class="bn-item" type="submit">{i_out}<span>Sign out</span></button>
  </form>
</nav>"#,
        home = format!(
            r#"<a class="bn-item{}" href="/app"{}>{i_house}<span>Home</span></a>"#,
            if active == Nav::Dashboard { " active" } else { "" },
            if active == Nav::Dashboard { r#" aria-current="page""# } else { "" },
            i_house = i_house(),
        ),
        lessons = format!(
            r#"<button class="bn-item" type="button" disabled title="Coming soon">{i_book}<span>Lessons</span><span class="soon">Soon</span></button>"#,
            i_book = i_book_open(),
        ),
        i_out = i_log_out(),
    )
}

/// Shell for signed-in pages: sidebar (desktop) / topbar + bottom nav (mobile).
pub fn app_shell(title: &str, user: &UserCtx, active: Nav, db_connected: bool, content: &str) -> String {
    format!(
        r##"<!doctype html>
<html lang="en" data-theme="light">
{head}
<body class="app-body">
<a class="skip-link" href="#main">Skip to content</a>
{sidebar_html}
{topbar_html}
<main class="main" id="main" tabindex="-1">
{content}
</main>
{bottomnav_html}
</body>
</html>"##,
        head = head(title),
        sidebar_html = sidebar(user, active, db_connected),
        topbar_html = topbar(),
        content = content,
        bottomnav_html = bottomnav(active),
    )
}

/// Honest 404 — same shell-less frame as the error page, with a way out.
pub fn not_found_page() -> String {
    format!(
        r#"<!doctype html>
<html lang="en" data-theme="light">
{head}
<body class="public-body">
<main class="card error-card" role="status">
<h1>There's no page here</h1>
<p class="muted">The link may be old, or mistyped. Nothing was broken — the demo app lives at the dashboard.</p>
<p><a class="btn btn-primary" href="/app">Go to the dashboard</a></p>
</main>
</body>
</html>"#,
        head = head("Page not found — Algo Basics"),
    )
}

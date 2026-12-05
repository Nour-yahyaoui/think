use actix_icons::icons;

/// Bump when any /static asset changes: appended as ?v= so browsers
/// can never serve a stale stylesheet or script after a deploy.
pub const ASSET_VER: &str = "2";

pub fn asset(path: &str) -> String {
    format!("{path}?v={ASSET_VER}")
}

/// HTML-escape a value interpolated into markup. Every user-controlled string
/// (profile names, emails, query echoes) passes through this — no exceptions.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Wrap an actix-icons SVG in the standard `.icon` span.
/// Decorative by default (`aria-hidden`): meaningful icons must carry their
/// label on the control itself (button text / `aria-label`), never on the art.
pub fn icon(svg: &str, extra_class: Option<&str>) -> String {
    match extra_class {
        Some(class) => format!(r#"<span class="icon {class}" aria-hidden="true">{svg}</span>"#),
        None => format!(r#"<span class="icon" aria-hidden="true">{svg}</span>"#),
    }
}

// ── verified actix-icons accessors (catalog-checked against the crate) ──────
// If the published 1.0.0 ever lacks one, swap to actix_icons::get("<kebab-name>")
// which returns Option<Icon>.

pub fn i_house() -> String { icon(&icons::house().to_string(), None) }
pub fn i_book_open() -> String { icon(&icons::book_open().to_string(), None) }
pub fn i_binary() -> String { icon(&icons::binary().to_string(), None) }
pub fn i_log_out() -> String { icon(&icons::log_out().to_string(), None) }
pub fn i_power() -> String { icon(&icons::power().to_string(), None) }
pub fn i_sun() -> String { icon(&icons::sun().to_string(), Some("icon-sun")) }
pub fn i_moon() -> String { icon(&icons::moon().to_string(), Some("icon-moon")) }
pub fn i_chevrons_left() -> String { icon(&icons::chevrons_left().to_string(), None) }
pub fn i_sparkles() -> String { icon(&icons::sparkles().to_string(), Some("icon-lg")) }

pub fn brand_logo() -> String {
    format!(
        r#"<img class="brand-logo" src="{}" alt="" aria-hidden="true">"#,
        asset("/static/img/logo-192.png")
    )
}

pub fn login_logo() -> String {
    format!(
        r#"<img class="login-logo" src="{}" alt="Think — learn, practice, master algorithms">"#,
        asset("/static/img/logo-512.png")
    )
}

/// Small pill marking a not-yet-enabled destination. Honest dead-button rule:
/// disabled controls say "Soon" and carry a title, never a fake route.
pub fn soon_pill() -> &'static str {
    r#"<span class="soon">Soon</span>"#
}

pub fn provider_badge(provider: &str) -> String {
    let label = match provider {
        "google" => "Google",
        "github" => "GitHub",
        "demo" => "Demo",
        other => other,
    };
    format!(r#"<span class="badge">{label}</span>"#)
}

/// Avatar: provider image when available, else the first letter of the name
/// on a grid-paper chip. Empty alt because the name sits right next to it.
pub fn avatar(name: &str, url: Option<&str>) -> String {
    match url {
        Some(src) => format!(
            r#"<img class="avatar" src="{}" alt="" referrerpolicy="no-referrer">"#,
            esc(src)
        ),
        None => {
            let initial = name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_else(|| "?".into());
            format!(r#"<span class="avatar avatar-letter" aria-hidden="true">{}</span>"#, esc(&initial))
        }
    }
}

/// Vendor logos for the login buttons — public marks, inline, 20px.
pub fn google_logo() -> &'static str {
    r##"<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true"><path fill="#4285F4" d="M22.56 12.25c0-.78-.07-1.53-.2-2.25H12v4.26h5.92c-.26 1.37-1.04 2.53-2.21 3.31v2.77h3.57c2.08-1.92 3.28-4.74 3.28-8.09z"/><path fill="#34A853" d="M12 23c2.97 0 5.46-.98 7.28-2.66l-3.57-2.77c-.98.66-2.23 1.06-3.71 1.06-2.86 0-5.29-1.93-6.16-4.53H2.18v2.84C3.99 20.53 7.7 23 12 23z"/><path fill="#FBBC05" d="M5.84 14.09c-.22-.66-.35-1.36-.35-2.09s.13-1.43.35-2.09V7.07H2.18C1.43 8.55 1 10.22 1 12s.43 3.45 1.18 4.93l2.85-2.22.81-.62z"/><path fill="#EA4335" d="M12 5.38c1.62 0 3.06.56 4.21 1.64l3.15-3.15C17.45 2.09 14.97 1 12 1 7.7 1 3.99 3.47 2.18 7.07l3.66 2.84c.87-2.6 3.3-4.53 6.16-4.53z"/></svg>"##
}

pub fn github_logo() -> &'static str {
    r##"<svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" fill="currentColor"><path d="M12 0C5.37 0 0 5.37 0 12c0 5.31 3.435 9.795 8.205 11.385.6.105.825-.255.825-.57 0-.285-.015-1.23-.015-2.235-3.015.555-3.795-.735-4.035-1.41-.135-.345-.72-1.41-1.23-1.695-.42-.225-1.02-.78-.015-.795.945-.015 1.62.87 1.845 1.23 1.08 1.815 2.805 1.305 3.495.995.105-.78.42-1.305.765-1.605-2.67-.3-5.46-1.335-5.46-5.925 0-1.305.465-2.385 1.23-3.225-.12-.3-.54-1.53.12-3.18 0 0 1.005-.315 3.3 1.23.96-.27 1.98-.405 3-.405s2.04.135 3 .405c2.295-1.56 3.3-1.23 3.3-1.23.66 1.65.24 2.88.12 3.18.765.84 1.23 1.905 1.23 3.225 0 4.605-2.805 5.625-5.475 5.925.435.375.81 1.095.81 2.22 0 1.605-.015 2.895-.015 3.3 0 .315.225.69.825.57A12.02 12.02 0 0 0 24 12c0-6.63-5.37-12-12-12z"/></svg>"##
}

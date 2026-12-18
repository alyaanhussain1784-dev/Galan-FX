//! Community and project links (shown in Help ▸, the About dialog, the start screen).

pub const APP_NAME: &str = "Galan-FX";
pub const WEBSITE: &str = "https://ilmu-mv.vercel.app";
pub const APP_PAGE: &str = "https://ilmu-mv.vercel.app/apps/galan-fx";
pub const GITHUB: &str = "https://github.com/alyaanhussain1784-dev";
pub const ISSUES: &str = "https://github.com/alyaanhussain1784-dev/issues";

/// Sibling apps (none for Galan-FX).
pub const SIBLINGS: &[(&str, &str)] = &[];

pub fn github_of(slug: &str) -> String {
    format!("https://github.com/alyaanhussain1784-dev/{slug}")
}
pub fn page_of(slug: &str) -> String {
    format!("https://ilmu-mv.vercel.app/apps/{slug}")
}

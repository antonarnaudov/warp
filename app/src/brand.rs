//! # Uncaged brand — the single source of truth.
//!
//! This is the ONE place to rebrand the product. Forking and making it your own
//! should touch exactly three locations, all pointed to from here:
//!
//! 1. **This file** — name, tagline, home URL, and the accent/ground palette.
//! 2. **`app/assets/bundled/svg/brand/`** — the logo: `uncaged-mark.svg` (the
//!    in-app monochrome glyph, drawn with the `rgb(255,0,0)` recolour sentinel)
//!    and `uncaged-icon.svg` (the colour app-icon master → `.icns` / PNGs).
//! 3. **`crates/uncaged_engine/src/catalog.rs`** — the AI providers/tools the
//!    "Connect a model" gallery offers.
//!
//! Nothing else should hard-code the name, colours, or logo path; reach for the
//! constants here instead so a rebrand is a one-file change.

#![allow(dead_code)]

use warpui::color::ColorU;

/// Product name, as shown in every user-facing surface.
pub const NAME: &str = "Uncaged";

/// Lowercase machine form (config dirs, ids, urls).
pub const NAME_LOWER: &str = "uncaged";

/// One-line description of what the product is.
pub const TAGLINE: &str = "No account. No cloud. No cage.";

/// The secondary line — what you get in exchange.
pub const SUBLINE: &str = "Your terminal. Your models. Uncaged.";

/// Primary domain (docs, marketing, downloads).
pub const DOMAIN: &str = "getuncaged.dev";

/// The project homepage on the web.
pub const WEBSITE_URL: &str = "https://getuncaged.dev";

/// The GitHub organization that owns the project.
pub const GITHUB_ORG: &str = "github.com/getuncaged";

/// Builds a repository URL from a path/fragment suffix at compile time. This is
/// the ONE place the repo base lives — a fork changes this single literal and
/// every in-app link (home, issues, discussions, docs) follows. Nothing else in
/// the codebase should hard-code the repo URL; reach for the constants below.
macro_rules! repo_url {
    ($suffix:literal) => {
        concat!("https://github.com/getuncaged/uncaged", $suffix)
    };
}

/// Project home (docs, issues, source).
pub const HOME_URL: &str = repo_url!("");
/// The repository README — the app's generic "learn more" destination.
pub const README_URL: &str = repo_url!("#readme");
/// The issue tracker.
pub const ISSUES_URL: &str = repo_url!("/issues");
/// The "open a new issue" form.
pub const NEW_ISSUE_URL: &str = repo_url!("/issues/new");
/// Community discussions.
pub const DISCUSSIONS_URL: &str = repo_url!("/discussions");
/// The privacy section of the README.
pub const PRIVACY_URL: &str = repo_url!("#privacy");

/// Bundled path to the in-app monochrome mark (recolour sentinel).
pub const MARK_SVG: &str = "bundled/svg/brand/uncaged-mark.svg";

/// Bundled path to the colour app-icon master.
pub const ICON_SVG: &str = "bundled/svg/brand/uncaged-icon.svg";

/// Build a `ColorU` from a `0xRRGGBB` literal (opaque).
pub fn rgb(hex: u32) -> ColorU {
    ColorU::new(
        ((hex >> 16) & 0xFF) as u8,
        ((hex >> 8) & 0xFF) as u8,
        (hex & 0xFF) as u8,
        255,
    )
}

/// The ember / ignition accent — the brand's one bold colour, warm on dark.
/// Gold → orange → red, so a gradient reads like a flame catching.
pub mod ember {
    pub const GOLD: u32 = 0xFFCE4E;
    pub const ORANGE: u32 = 0xFF7A18;
    pub const RED: u32 = 0xFF3B47;
    /// The single accent for one-colour contexts (links, focus, the prompt).
    pub const ACCENT: u32 = ORANGE;
}

/// Warm "night-workbench" neutrals for the default theme — a near-black with a
/// slight ember bias, never a dead grey.
pub mod ground {
    pub const BASE: u32 = 0x0E0D0C;
    pub const PANEL: u32 = 0x17140F;
    pub const RAISED: u32 = 0x1F1B15;
    pub const LINE: u32 = 0x2C2620;
    pub const INK: u32 = 0xECE6DC;
    pub const MUTED: u32 = 0x8C8378;
    pub const FAINT: u32 = 0x5A5349;
}

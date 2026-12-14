//! Runnable native Adwaita widget gallery and mock desktop context window in Rune.
//!
//! Run interactively with `cargo run`, or capture headless snapshots with `--scene <name> --snap <path>`.

#![forbid(unsafe_code)]

use rune::AppSpec;
use rune_adwaita::FAMILIES;
mod context_window;
mod gallery;
use gallery::{AppState, Surface, on_key, view};

pub fn app_spec() -> AppSpec<AppState> {
    AppSpec {
        scenes: &[
            ("gallery-light", |s| {
                s.surface = Surface::Gallery;
                s.dark = false;
                s.unfocused = false;
            }),
            ("gallery-dark", |s| {
                s.surface = Surface::Gallery;
                s.dark = true;
                s.unfocused = false;
            }),
            ("context-light", |s| {
                s.surface = Surface::ContextOnly;
                s.dark = false;
                s.unfocused = false;
            }),
            ("context-dark", |s| {
                s.surface = Surface::ContextOnly;
                s.dark = true;
                s.unfocused = false;
            }),
            ("context-backdrop-light", |s| {
                s.surface = Surface::ContextOnly;
                s.dark = false;
                s.unfocused = true;
            }),
            ("context-backdrop-dark", |s| {
                s.surface = Surface::ContextOnly;
                s.dark = true;
                s.unfocused = true;
            }),
        ],
        families: FAMILIES,
        on_key: Some(on_key),
        ..AppSpec::new(
            "Adwaita · Desktop controls",
            (1112.0, 920.0),
            AppState::default,
            view,
        )
    }
}

fn main() {
    rune::run(app_spec());
}

#[cfg(test)]
mod tests;

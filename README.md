# runestone

Layered desktop UI framework and theme workspace built on Rune.

## Layout

- `src/`: the `runestone` library crate, exposing opt-in levels of abstraction:
  - `runestone::theme`: theme contract (`Theme`, `WindowTheme`, `Chrome`, `Surface`, backdrop, reduced motion).
  - `runestone::shell`: desktop app shell (`Desktop`, `Shell`, `Panes`, `Appearance`, `Overlays`, `Action`, `Popup`, `spec`, `scroll_edges`).
  - `runestone::log`: bounded, UTF-8 chunked virtual log pane with exact copy across unmounted rows.
  - `runestone::composer`: multi-line `TextEdit` composer with optional slots and app-owned input hooks (see [slash suggestions](tests/composer.rs)).
  - `runestone::transcript`: virtualized reading column with user bubbles, assistant prose slot, attention cards, and nested collapsible disclosures/groups.
  - `runestone::testing`: headless in-process `rune::Runtime` test helpers.
- `themes/rune-adwaita/`: self-contained Adwaita theme crate (with its own `tokens.json`) and runnable native widget gallery binary.
- `verification/rune_window.py`: stdlib Python `--inspect-socket` live-window test helper shared by consuming apps.

See [docs/pdr/runestone.md](docs/pdr/runestone.md) for product intent and cross-cutting constraints.

## Building and running

Requires a Rust toolchain supporting edition 2024 and Linux Wayland, XKB, and Vulkan development/runtime libraries.

```sh
cargo test --workspace
cargo run -p rune-adwaita
```

## Using `runestone` from an external app

Depend on `runestone` and whichever theme crate you choose (`themes/rune-adwaita/`), and copy Rune's `[patch.crates-io]` table from [Cargo.toml](Cargo.toml) to your app's root `Cargo.toml`:

```toml
runestone = { path = "../runestone" }
rune-adwaita = { path = "../runestone/themes/rune-adwaita" }
```

Use only the layers your app needs: `runestone::theme` alone for custom layouts, `runestone::shell` for window chrome, overlays, and appearance policy, and `runestone::log`, `runestone::composer`, or `runestone::transcript` for higher-level views.

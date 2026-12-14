# Working Rules

This repository holds `runestone`, a layered Rune desktop UI framework and theme workspace for building desktop apps (agent UIs, editors, tools) quickly while swapping full look-and-feel themes cleanly (`rune-adwaita` today, other themes later). Applications live outside this repository.

- Read [docs/pdr/runestone.md](docs/pdr/runestone.md) before changing abstraction layers, reduced-motion behavior, text-renderer handling, or verification expectations.
- Keep the root `runestone` crate theme- and backend-agnostic: never depend on a specific theme crate or app backend.
- Keep theme crates under `themes/` self-contained (for example `themes/rune-adwaita/` bundles its own `tokens.json` with no dependency on `../ui-kits/`). Theme crates may keep their own gallery binary for direct visual inspection.
- Keep `cargo fmt` scoped to workspace crates rather than `--all` if it traverses path dependencies.
- Keep both headless `rune::Runtime` tests (`cargo test --workspace`) and the shared live-window `--inspect-socket` helper (`verification/rune_window.py`) working.

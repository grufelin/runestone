# Runestone

## Purpose

Provide a reusable, layered Rune desktop UI framework and theme workspace so new desktop apps (agent UIs, editors, tools) can be built quickly while swapping full look-and-feel styles cleanly (`rune-adwaita` today, other themes such as `rune-shadcn` later).

## Abstraction layers and scope

- **Core framework (`runestone`):** a single theme- and backend-agnostic library crate exposing opt-in levels of abstraction so apps only use what they need:
  - **Theme contract (`runestone::theme`):** covers colors, surfaces (`window`, `panel`, `card`, `recessed`), shapes, sizing, typography, motion, glyphs, backdrop chrome, and flat action skins without coupling callers to any specific theme.
  - **App shell (`runestone::shell`):** reusable window plumbing shared across desktop apps: resizable panes, optional headerbar, tabs, and secondary panel, unified overlay/popover/dialog/toast host with deterministic Escape order, focus restoration, selection-safe popovers, optional command palette, and window-wide appearance policies.
  - **Reusable views (`runestone::log`, `runestone::composer`, `runestone::transcript`):** higher-level desktop building blocks covering bounded virtualized log panes (chunked for large single-line outputs with exact CRLF copy across unmounted rows), a minimal composer (subtle empty-state placeholder `Press Enter to send...`, `Enter` to send, `Shift+Enter` for newline, `/` for suggestions, no forced Send or Command buttons below), and a virtualized transcript (centered reading column, user bubbles, assistant prose render callback without a built-in Markdown engine, attention cards, quiet nested collapsible disclosures/groups, and scroll anchoring).
  - **Test helpers (`runestone::testing`):** in-process headless `rune::Runtime` helpers.
- **Themes (`themes/`):** self-contained theme crates implementing `runestone::theme::Theme` (starting with `themes/rune-adwaita/`, bundling its own `tokens.json` with no dependency on `ui-kits/`). Themes supply component styling without forcing a platform HIG layout onto apps, and may keep their own standalone widget gallery binary for direct visual inspection.
- **Applications stay separate:** this workspace contains only the library, themes, and shared live-window verification helper (`verification/rune_window.py`), with no internal app demos. Real apps live outside this repository.

## Cross-cutting requirements

- **Reduced motion:** honor both host reduced-motion preferences and an explicit app override. When reduced motion is enabled, disable all transitions, drop shadows, blurs, and edge fades, keeping crisp 1px borders so popovers and dropdowns stay distinct. With reduced motion off, themes may use soft layered shadows (as Adwaita does on popovers and dropdowns).
- **Multiple text renderers:** allow switching Rune's font smoothing modes at runtime with truthful GPU capability fallback reporting, and rely on zero-warmup system font discovery via `AppSpec::families`.
- **Automated UI verification:** support both headless in-process tests (`rune::Runtime`, snapshots, tree dumps) and live-window automation over `--inspect-socket`.

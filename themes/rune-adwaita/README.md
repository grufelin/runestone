# rune-adwaita

Adwaita for Rune, with a native gallery. The library embeds its crate-local [tokens.json](tokens.json) and parses each color scheme on first use, with no runtime or build dependency on `ui-kits/`.

## Using the theme from another workspace

The executable chooses `rune_adwaita::theme()` once and stores the returned [`runestone::theme::Theme`](../../src/theme.rs) in app state. Set `AppSpec::families` from `theme.families` at startup. Changing the theme in state replaces the widget scopes. Font family registration belongs to the host.

Shell and view code depends on `runestone`, `rune` and `rune-kit-core`. Ordinary widgets only need Rune and `cx.kit()`. The `rune-kit` facade re-exports the same types. External workspaces depend on `runestone`, `rune-adwaita`, and Rune, and copy the `[patch.crates-io]` table from [../../Cargo.toml](../../Cargo.toml) to their workspace root (Cargo ignores patches in dependencies).

```rust
use rune::{Cx, El, col};
use rune_kit_core::{Button, KitCx, KitEnv};
use runestone::theme::Theme;

pub struct State {
    pub theme: Theme,
    pub backdrop: bool,
    pub reduced_motion: Option<bool>,
}

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    if let Some(on) = s.reduced_motion {
        cx.reduced_motion(on);
    }
    let style = s.theme.for_window(cx, s.backdrop);
    let chrome = style.chrome(&KitEnv::of(cx));
    let body = cx.with_kit(&style.window, |cx| {
        let k = cx.kit();
        col()
            .fill(k.c.page)
            .gap(chrome.gap)
            .child(Button::new("Save").skin(chrome.primary).build(&k))
            .on_window_focus(|s: &mut State, focused, _| s.backdrop = !focused)
    });
    style.root(body)
}
```

Each of `window`, `panel`, `card` and `recessed` is a cached `KitTheme`. Use `cx.with_kit` around a subtree or `style.card.kit(&env)` for an explicit preview. Paint the surface with `k.c.page`. Use `chrome` for header colors, navigation and data selection, spacing, scroll bars and solid primary/destructive skins. Rune's stock contrast button adds a gradient. The supplied skins keep the fill flat.

`KitEnv` supplies scheme, increased contrast, text scale and hour cycle. The accent stays Adwaita blue. Window focus comes from `on_window_focus`. Initialize `backdrop` to false for a focused window. For previews, `theme.variant(backdrop, reduced)` selects both flags explicitly.

Leave `reduced_motion` at `None` to follow the host. Apply overrides before choosing the window theme. Wrap the entire tree including overlays in `style.root` to snap layout and opacity changes. With motion enabled, dropdowns and popovers use the two soft shadows from libadwaita 1.10. Reduced motion replaces them with a stronger 1px border and disables backdrop blur. The reduced kits also disable hover, press, control, disclosure and overlay transitions. Use `style.reduced_motion()` to omit custom loops, explicit fades and other app-owned effects. A theme cannot intercept arbitrary animation code.

## Library and gallery

- [Theme mapping](src/theme.rs) and [tokens](src/tokens.rs) implement the desktop contract. The fixed `kit(dark)`, `kit_on_card(dark)` and `kit_recessed(dark)` helpers remain available for static previews.
- [Widgets](src/widgets.rs) and [icons](src/icons.rs) are optional Adwaita-specific helpers. Pass the appropriate surface kit to `adwaita_select`.
- [Gallery](src/gallery.rs) and [context window](src/context_window.rs) belong to the binary. [Desktop tests](tests/desktop.rs) exercise the public interface and [gallery tests](src/tests.rs) exercise the six scenes and input handling.

## Build, run, and test

Requires a Rust toolchain supporting edition 2024 and Linux desktop/Vulkan libraries (`libwayland-dev`, `libxkbcommon-dev`, `pkg-config`, Vulkan driver).

From the `runestone/` workspace root:

```sh
cargo build -p rune-adwaita -j 4
cargo run -p rune-adwaita -j 4
cargo test -p rune-adwaita -j 4
```

## Headless snapshots and tree dumps

Built-in `--scene` targets match the kit's previews in `kits/adwaita/previews/`:

```sh
mkdir -p artifacts

./target/debug/rune-adwaita --scene gallery-light --size 1137x1473 --snap artifacts/gallery.png --tree artifacts/gallery.json
./target/debug/rune-adwaita --scene gallery-dark --size 1137x1473 --snap artifacts/gallery-dark.png
./target/debug/rune-adwaita --scene context-light --size 1040x482 --snap artifacts/context.png
./target/debug/rune-adwaita --scene context-dark --size 1040x482 --snap artifacts/context-dark.png
./target/debug/rune-adwaita --scene context-backdrop-light --size 1040x482 --snap artifacts/context-backdrop.png
./target/debug/rune-adwaita --scene context-backdrop-dark --size 1040x482 --snap artifacts/context-backdrop-dark.png
```

`target/` and `artifacts/` are gitignored locally.

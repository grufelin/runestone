mod common;

use rune::{ColorScheme, Cx, Env, col};
use rune_kit_core::{Kit, KitCx};
use runestone::{
    shell::{self, Action, Desktop, Panes, Shell},
    testing::{advance, runtime},
    theme::ResolvedAppearance,
};

struct App(Shell);

impl Desktop for App {
    fn shell(&self) -> &Shell {
        &self.0
    }
    fn shell_mut(&mut self) -> &mut Shell {
        &mut self.0
    }
    fn actions(&self) -> &[Action<Self>] {
        &[]
    }

    fn content(&self, cx: &mut Cx<Self>, style: &ResolvedAppearance<'_>) -> Panes {
        let expected_dark = self.0.appearance.scheme() == ColorScheme::Dark;
        assert_eq!(style.env.dark, expected_dark);
        assert_eq!(style.chrome.header, Kit::neutral(expected_dark).c.page);
        for kit in [
            cx.kit(),
            style.window(),
            style.panel(),
            style.card(),
            style.recessed(),
        ] {
            assert_eq!(kit.dark, expected_dark);
            assert_eq!(kit.ty.body.size, 18.);
            assert_eq!(kit.ty.ui.weight, 500.);
            assert_eq!(kit.metrics.text_area.unwrap().style.weight, 500.);
        }
        Panes {
            main: col(),
            sidebar: col(),
            secondary: None,
            header: None,
            tabs: None,
        }
    }
}

#[test]
fn app_chrome_and_scopes_follow_startup_and_runtime_overrides_on_a_light_host() {
    let spec = shell::spec("Appearance", (800., 600.), &common::theme(), || {
        let mut shell = Shell::new(common::theme());
        shell.appearance.set_initial_scheme(ColorScheme::Dark);
        shell.appearance.set_base_size(Some(18.));
        shell.appearance.set_text_weight(Some(500.));
        App(shell)
    });
    let mut rt = runtime(spec, Env::new(false, 1.));
    for scheme in [ColorScheme::Light, ColorScheme::Dark, ColorScheme::System] {
        rt.update(move |s, tx| s.0.appearance.set_scheme(scheme, tx));
        advance(&mut rt, 0.2);
    }
}

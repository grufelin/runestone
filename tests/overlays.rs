mod common;

use rune::{Cx, Env, Key, KeyEvent, Runtime, col, text};
use rune_kit_core::{KitCx, Select};
use runestone::{
    shell::{self, Action, Desktop, Overlay, Panes, Popup, Shell},
    testing::{advance, click, runtime},
    theme::ResolvedAppearance,
};

struct App {
    shell: Shell,
}

impl Desktop for App {
    fn shell(&self) -> &Shell {
        &self.shell
    }
    fn shell_mut(&mut self) -> &mut Shell {
        &mut self.shell
    }
    fn actions(&self) -> &[Action<Self>] {
        &[]
    }

    fn content(&self, _: &mut Cx<Self>, _: &ResolvedAppearance<'_>) -> Panes {
        Panes {
            main: col()
                .child(text("Draft").key("draft").focusable(true))
                .child(text("Selected words").key("prose").selectable(true)),
            sidebar: col(),
            secondary: None,
            header: None,
            tabs: None,
        }
    }

    fn popover(&self, _: &str, cx: &mut Cx<Self>) -> Popup {
        let mut panel: Popup = col().into();
        let select = Select::new("choice", &["Light", "Dark"])
            .current(Some("Light"))
            .open(self.shell.overlays.menu() == Some("choice"))
            .on_toggle(|s: &mut App| s.shell.overlays.toggle_menu("choice"))
            .on_choose(|s: &mut App, _, _| s.shell.overlays.close_menu())
            .build(&cx.kit(), &mut panel.menus)
            .keeps_text_selection();
        panel.body = col()
            .child(text("Option").key("option").focusable(true))
            .child(select);
        panel
    }
}

fn app() -> Runtime<App> {
    let spec = shell::spec("Test", (800., 600.), &common::theme(), || {
        let mut shell = Shell::new(common::theme());
        shell.appearance.reduced_motion = Some(true);
        App { shell }
    });
    let mut rt = runtime(spec, Env::new(false, 1.));
    rt.update(|_, tx| tx.focus("draft", true));
    advance(&mut rt, 0.2);
    assert_focused(&rt, "draft");
    rt
}

fn assert_focused(rt: &Runtime<App>, key: &str) {
    let focused = rt.elements().into_iter().find(|e| e.focused);
    assert_eq!(focused.and_then(|e| e.key).as_deref(), Some(key));
}

fn escape(rt: &mut Runtime<App>) {
    rt.key(KeyEvent::from(Key::Escape));
    advance(rt, 0.2);
}

#[test]
fn replacing_suggestions_with_an_interactive_popup_returns_focus_to_the_draft() {
    let mut rt = app();
    rt.update(|s, _| s.shell.overlays.open_passive_popover("suggest", "draft"));
    advance(&mut rt, 0.2);
    assert_focused(&rt, "draft");
    rt.update(|s, tx| {
        s.shell
            .overlays
            .open_popover_at("options", String::from("draft"), tx);
        tx.focus("option", true);
    });
    advance(&mut rt, 0.2);
    assert_focused(&rt, "option");
    escape(&mut rt);
    assert_focused(&rt, "draft");
}

#[test]
fn escape_closes_child_then_popover_then_toast() {
    let mut rt = app();
    rt.update(|s, tx| {
        let overlays = &mut s.shell.overlays;
        overlays.toast = Some("Saved".into());
        overlays.open_popover_at("options", "draft", tx);
        tx.select_text("prose", 0..8);
    });
    advance(&mut rt, 0.2);
    click(&mut rt, "choice-trigger");
    assert!(rt.find("option1").is_some());
    assert_eq!(rt.selection().unwrap().text(), "Selected");
    escape(&mut rt);
    assert!(rt.find("option1").is_none());
    assert!(rt.find("choice-trigger").is_some());
    assert_eq!(rt.selection().unwrap().text(), "Selected");
    escape(&mut rt);
    assert_focused(&rt, "draft");
    assert!(rt.state.shell.overlays.toast.is_some());
    escape(&mut rt);
    assert!(rt.state.shell.overlays.toast.is_none());
}

#[test]
fn a_passive_request_cannot_replace_a_dialog_or_add_a_child_menu_to_it() {
    let mut rt = app();
    rt.update(|s, tx| {
        let overlays = &mut s.shell.overlays;
        overlays.open(
            Overlay::Dialog {
                id: "confirm",
                title: "Confirm",
            },
            tx,
        );
        overlays.open_passive_popover("suggest", "draft");
        overlays.toggle_menu("choice");
    });
    advance(&mut rt, 0.2);
    assert!(matches!(
        rt.state.shell.overlays.active(),
        Some(Overlay::Dialog { .. })
    ));
    assert_eq!(rt.state.shell.overlays.menu(), None);
}

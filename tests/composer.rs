mod common;

use rune::{Cx, Env, Key, KeyEvent, Runtime, TextEdit, Tx, col, text};
use rune_kit_core::{KitCx, TextInput};
use runestone::{
    composer::Composer,
    shell::{self, Action, Desktop, Overlay, Panes, Popup, Shell},
    testing::{advance, click, runtime},
    theme::ResolvedAppearance,
};

struct Editor {
    shell: Shell,
    search: TextEdit,
    draft: TextEdit,
    sent: Vec<String>,
}

impl Editor {
    fn edited(&mut self, tx: &mut Tx) {
        let overlays = &mut self.shell.overlays;
        if self.draft.text.starts_with('/') {
            overlays.open_passive_popover("commands", "draft");
        } else if matches!(overlays.active(), Some(Overlay::Popover(p)) if p.id == "commands") {
            overlays.dismiss(tx);
        }
    }
}

impl Desktop for Editor {
    fn shell(&self) -> &Shell {
        &self.shell
    }
    fn shell_mut(&mut self) -> &mut Shell {
        &mut self.shell
    }
    fn actions(&self) -> &[Action<Self>] {
        &[]
    }

    fn content(&self, cx: &mut Cx<Self>, _: &ResolvedAppearance<'_>) -> Panes {
        let composer = Composer {
            key: "draft",
            placeholder: "Press Enter to send...",
            draft: |s: &mut Self| &mut s.draft,
            submit: |s, _| s.sent.push(s.draft.text.clone()),
            top: None,
            actions: None,
        }
        .build_with(&self.draft, &cx.kit(), |area| area.on_change(Self::edited));
        Panes {
            main: col().child(composer),
            sidebar: col().child(
                TextInput::new(&self.search)
                    .on_edit(|s: &mut Self| &mut s.search)
                    .build(&cx.kit())
                    .key("search"),
            ),
            secondary: None,
            header: None,
            tabs: None,
        }
    }

    fn popover(&self, _: &str, _: &mut Cx<Self>) -> Popup {
        text("Review").key("review").focusable(true).into()
    }
}

fn editor() -> Runtime<Editor> {
    let spec = shell::spec("Editor", (800., 600.), &common::theme(), || Editor {
        shell: Shell::new(common::theme()),
        search: TextEdit::default(),
        draft: TextEdit::default(),
        sent: vec![],
    });
    let mut rt = runtime(spec, Env::new(false, 1.));
    rt.set_system_reduced_motion(true);
    click(&mut rt, "draft");
    rt
}

fn press(rt: &mut Runtime<Editor>, key: Key) {
    rt.key(KeyEvent::from(key));
    advance(rt, 0.2);
}

#[test]
fn suggestions_leave_the_draft_editable_until_the_trigger_is_removed() {
    let mut rt = editor();
    press(&mut rt, Key::Text("/".into()));
    assert!(rt.find("review").is_some());
    press(&mut rt, Key::Text("r".into()));
    assert_eq!(rt.state.draft.text, "/r");
    press(&mut rt, Key::Backspace);
    press(&mut rt, Key::Backspace);
    assert!(rt.state.draft.text.is_empty());
    assert!(rt.find("review").is_none());
}

#[test]
fn shift_enter_inserts_a_newline_and_enter_submits_once() {
    let mut rt = editor();
    press(&mut rt, Key::Text("first".into()));
    let mut newline = KeyEvent::from(Key::Enter);
    newline.mods.shift = true;
    rt.key(newline);
    advance(&mut rt, 0.2);
    assert!(rt.state.sent.is_empty());
    press(&mut rt, Key::Text("second".into()));
    press(&mut rt, Key::Enter);
    assert_eq!(rt.state.sent, ["first\nsecond"]);
}

#[test]
fn closing_the_palette_returns_typing_to_the_focused_editor_without_suggestions() {
    let mut rt = editor();
    rt.update(|s, tx| {
        s.shell.overlays.editor_anchors = &["search", "draft"];
        s.shell.overlays.open(Overlay::Palette, tx);
    });
    advance(&mut rt, 0.2);
    assert!(rt.find("command-search").is_some());
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Text("hello".into()));
    assert!(rt.state.search.text.is_empty());
    assert_eq!(rt.state.draft.text, "hello");
}

#[test]
fn replacing_suggestions_returns_typing_to_the_draft_instead_of_sidebar_search() {
    let mut rt = editor();
    press(&mut rt, Key::Text("/".into()));
    rt.update(|s, tx| {
        s.shell.overlays.open_popover_at("options", "draft", tx);
        tx.focus("review", true);
    });
    advance(&mut rt, 0.2);
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.focused && e.key.as_deref() == Some("review"))
    );
    press(&mut rt, Key::Escape);
    press(&mut rt, Key::Text("r".into()));
    assert!(rt.state.search.text.is_empty());
    assert_eq!(rt.state.draft.text, "/r");
}

use rune::text::TextSystem;
use rune::{
    Color, Cx, El, Env, GrowthSpec, Key, KeyEvent, Mods, Runtime, ScrollSpec, TextStyle, col, el,
};
use runestone::log::Log;
use std::rc::Rc;
const MONO: TextStyle = TextStyle::new(16.0, 400.0).mono();

fn frames<S: 'static>(runtime: &mut Runtime<S>, count: usize) {
    for _ in 0..count {
        runtime.frame(1.0 / 60.0);
    }
}

fn key<S: 'static>(runtime: &mut Runtime<S>, key: Key) {
    let mods = Mods {
        cmd: matches!(key, Key::Command(_)),
        ..Mods::default()
    };
    runtime.key(KeyEvent { key, mods });
    frames(runtime, 3);
}
#[test]
fn copies_a_partial_range_across_unmounted_lines_with_crlf() {
    let raw = (0..300)
        .map(|i| {
            if i == 12 {
                "\r\n".to_owned()
            } else {
                format!("{i:03} test line\r\n")
            }
        })
        .collect::<String>();
    drag_copy(&raw, 560., |i| raw.find(&format!("{i:03} test")).unwrap());
}

#[test]
fn copies_one_megabyte_line_without_chunk_separators() {
    let raw = "0123456789abcdef".repeat(65536);
    // One chunk fits across this viewport, so the two hit positions are unambiguous.
    drag_copy(&raw, 3200., |i| i * 256);
}

fn drag_copy(raw: &str, width: f32, start_of: impl Fn(usize) -> usize) {
    let log = Rc::new(Log::new(raw.to_owned()));
    fn view(_: &Rc<Log>, _: &mut Cx<Rc<Log>>) -> El {
        col()
            .w_full()
            .h_full()
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .child(
                col()
                    .key("conversation")
                    .w_full()
                    .growth(GrowthSpec::default())
                    .virtual_rows(
                        6,
                        160.0,
                        |_: &Rc<Log>, index| format!("message-{index}").into(),
                        |log: &Rc<Log>, index| {
                            if index == 0 {
                                col().w_full().child(log.pane::<Rc<Log>>(
                                    "output",
                                    MONO,
                                    Color::WHITE,
                                ))
                            } else {
                                el().h(160.0)
                            }
                        },
                    ),
            )
    }
    let mut fonts = TextSystem::new(&[], ("sans-serif", "ui-monospace, monospace"));
    let advance = fonts.layout_live("0000", MONO, 1.).width() / 4.;
    let mut rt = Runtime::with_text(log, view, (width, 350.0), Env::new(true, 1.0), fonts);
    let clipboard = rune::clipboard::memory();
    rt.use_clipboard(&clipboard);
    frames(&mut rt, 10);
    let point = |rt: &Runtime<Rc<Log>>, index, bytes: f32| {
        let suffix = format!("/line-{index}");
        let row = rt
            .elements()
            .into_iter()
            .find(|el| el.path.ends_with(&suffix))
            .unwrap();
        assert!(
            row.visible[3] > 0.0,
            "selection endpoint {index} is visible"
        );
        (
            row.rect[0] + 10.0 + advance * bytes,
            row.rect[1] + row.rect[3] / 2.0,
        )
    };
    let start = point(&rt, 2, 4.0);
    rt.pointer_move(start.0, start.1);
    rt.pointer_down(start.0, start.1);
    frames(&mut rt, 1);
    for _ in 0..6 {
        rt.wheel(200.0, 160.0, -160.0);
        rt.pointer_move(65.0, 240.0);
        frames(&mut rt, 1);
    }
    frames(&mut rt, 30);
    assert!(!rt.elements().iter().any(|el| el.path.ends_with("/line-2")));
    let end_row = rt
        .elements()
        .into_iter()
        .filter(|el| el.visible[3] > 10.0)
        .filter_map(|el| {
            el.key
                .as_ref()?
                .strip_prefix("line-")?
                .parse::<usize>()
                .ok()
        })
        .find(|&index| index > 35)
        .unwrap();
    let end = point(&rt, end_row, 8.0);
    rt.pointer_move(end.0, end.1);
    frames(&mut rt, 2);
    rt.pointer_up(end.0, end.1);
    frames(&mut rt, 2);
    key(&mut rt, Key::Command('c'));
    let start_byte = start_of(2) + 4;
    let end_byte = start_of(end_row) + 8;
    assert!(
        clipboard
            .text()
            .as_deref()
            .is_some_and(|copied| copied.as_str() == &raw[start_byte..end_byte]),
        "copy must match the exact source range, including original line endings"
    );
}

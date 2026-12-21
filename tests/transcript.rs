mod common;

use rune::{Cx, El, Env, Key, KeyEvent, Runtime, col};
use rune_kit_core::KitEnv;
use runestone::{
    log::Log,
    testing::{advance, click},
    theme::Theme,
    transcript::{Body, Disclosure, Row, Status, Transcript, plain_text},
};
use std::rc::Rc;

struct Reader {
    theme: Theme,
    threads: [Rc<Transcript>; 2],
    current: usize,
    rows: Vec<Row>,
}

fn view(reader: &Reader, cx: &mut Cx<Reader>) -> El {
    let style = reader.theme.for_window(cx, false).resolve(KitEnv::of(cx));
    let transcript = reader.threads[reader.current].view(
        reader,
        |s| &s.rows,
        None,
        &style,
        |s, k| plain_text(s, k),
        |s, id, open| {
            if let Body::Disclosure(d) = &mut s.rows[id as usize].body {
                d.expanded = open;
            }
        },
    );
    style.theme.root(col().w_full().h_full().child(transcript))
}

fn reader() -> Runtime<Reader> {
    let mut rows: Vec<Row> = (0..60)
        .map(|i| Row::new(i, Body::user(format!("Message {i}"))))
        .collect();
    for id in [56, 59] {
        rows[id].body = Body::Disclosure(Disclosure {
            title: "Show log".into(),
            expanded: false,
            icon: None,
            status: Status::Completed,
            log: Some(Rc::new(Log::new("output\n".repeat(200)))),
        });
    }
    let reader = Reader {
        theme: common::theme(),
        threads: [Transcript::new(1), Transcript::new(2)],
        current: 0,
        rows,
    };
    let mut rt = Runtime::new(reader, view, (800., 500.), Env::new(false, 1.));
    rt.set_system_reduced_motion(true);
    advance(&mut rt, 0.3);
    rt
}

fn append(rt: &mut Runtime<Reader>) {
    rt.update(|s, _| {
        s.rows
            .push(Row::new(60, Body::Assistant("More output".into())))
    });
    advance(rt, 0.3);
}

fn y(rt: &Runtime<Reader>, key: &str) -> f32 {
    rt.presented(key).unwrap().0[1]
}

#[test]
fn expanding_an_earlier_log_holds_its_header_in_place_across_appends() {
    let mut rt = reader();
    let before = y(&rt, "trace-56");
    click(&mut rt, "trace-56");
    assert!(rt.find("thread-1-log-56").is_some());
    append(&mut rt);
    assert!((before - y(&rt, "trace-56")).abs() < 1.);
    click(&mut rt, "latest");
    assert!(rt.find("latest").is_none());
    assert!(rt.find("row-60").is_some());
}

#[test]
fn expanding_the_last_log_keeps_following_the_tail() {
    let mut rt = reader();
    click(&mut rt, "trace-59");
    assert!(rt.find("thread-1-log-59").is_some());
    append(&mut rt);
    assert!(rt.find("latest").is_none());
    assert!(rt.find("row-60").is_some());
}

#[test]
fn switching_threads_restores_the_readers_position_after_keyboard_scrolling() {
    let mut rt = reader();
    rt.update(|_, tx| tx.focus("thread-1", true));
    advance(&mut rt, 0.2);
    for _ in 0..5 {
        rt.key(KeyEvent::from(Key::Up));
        advance(&mut rt, 0.15);
    }
    assert!(rt.find("latest").is_some());
    let before = y(&rt, "trace-56");
    for current in [1, 0] {
        rt.update(move |s, tx| {
            s.current = current;
            s.threads[current].restore(tx);
        });
        advance(&mut rt, 0.3);
        assert_eq!(rt.find("latest").is_some(), current == 0);
    }
    assert!((before - y(&rt, "trace-56")).abs() < 1.);
}

#[test]
fn user_messages_keep_selectable_text_and_support_attachment_only_bubbles() {
    let mut rt = reader();
    rt.update(|s, _| {
        s.rows = vec![
            Row::new(0, Body::user("Question")),
            Row::new(
                1,
                Body::User {
                    text: String::new(),
                    attachments: vec!["notes.txt".into()],
                },
            ),
        ];
    });
    advance(&mut rt, 0.2);
    assert!(rt.find("message-attachment-0").is_some());
    rt.update(|_, tx| tx.select_text("message", 0..3));
    advance(&mut rt, 0.2);
    assert_eq!(rt.selection().unwrap().text(), "Que");
}

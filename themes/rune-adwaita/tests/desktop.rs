use rune::{Anim, Color, Cx, El, Env, HourCycle, Runtime, Spring, col, el};
use runestone::theme::Theme;
use rune_kit::{KitCx, KitEnv, PopupBackdrop, TextRole};

fn hex(value: &str) -> Color {
    rune::color::hex(value).unwrap()
}

#[test]
fn surfaces_and_chrome_follow_window_state_without_dimming_documents() {
    let theme = rune_adwaita::theme();
    for (dark, window, card, field, recessed, header, ink, dim, panels, selections) in [
        (
            false,
            "#fafafb",
            "#ffffff",
            "#e6e6e7",
            "#ffffff",
            "#ffffff",
            "#323237",
            "#969699",
            ["#ebebed", "#f2f2f4"],
            ["#d8d8db", "#dfdfe1"],
        ),
        (
            true,
            "#222226",
            "#343437",
            "#434347",
            "#1d1d20",
            "#2e2e32",
            "#ffffff",
            "#919193",
            ["#2e2e32", "#28282c"],
            ["#434347", "#3e3e41"],
        ),
    ] {
        let env = KitEnv::new(dark);
        for backdrop in [false, true] {
            let i = backdrop as usize;
            for reduced in [false, true] {
                let style = theme.variant(backdrop, reduced);
                let chrome = style.chrome(&env);
                assert_eq!(chrome.header, hex(if backdrop { window } else { header }));
                assert_eq!(chrome.header_ink, hex(if backdrop { dim } else { ink }));
                assert_eq!(chrome.navigation_selection, hex(selections[i]));
                assert_ne!(chrome.navigation_selection, chrome.data_selection);
                assert_eq!(chrome.primary.fill, hex("#3584e4"));
                assert!(chrome.primary.sheen.is_none() && chrome.destructive.shadows.is_empty());
                assert_eq!(style.card.kit(&env).c.bg_base, hex(field));
                assert_eq!(style.recessed.kit(&env).c.bg_base, hex(recessed));
                for (scope, fill) in [
                    (&style.window, window),
                    (&style.panel, panels[i]),
                    (&style.card, card),
                    (&style.recessed, recessed),
                ] {
                    let k = scope.kit(&env);
                    assert_eq!(k.c.page, hex(fill));
                    assert_eq!(k.c.text_base, hex(ink));
                    assert!(
                        TextRole::ALL
                            .iter()
                            .all(|&role| k.roles.get(role).is_some())
                    );
                    assert_eq!(k.metrics.divider_thickness, Some(1.0));
                    assert_eq!(k.metrics.disclosure_header_height, Some(38.0));
                    assert_eq!(k.metrics.keybind.unwrap().radius, 6.0);
                    assert_eq!(k.metrics.image_zoom.unwrap().stage_bar_border_width, 1.0);
                    assert_eq!(k.metrics.standard_switch.unwrap().track_width, 48.0);
                    assert_eq!(k.metrics.popup_backdrop, Some(PopupBackdrop::NONE));
                    assert!(k.elevation.overlay.is_empty());
                    assert_eq!(k.elevation.input().len(), 1);
                    assert_eq!(k.elevation.input()[0].blur, 0.);
                    let menu = &k.elevation.floating;
                    let panel = &k.elevation.md;
                    assert_eq!(menu.len(), panel.len() + 1);
                    assert_eq!(
                        menu[0].color,
                        k.metrics.popover.unwrap().border_color.unwrap()
                    );
                    if reduced {
                        assert!(panel.is_empty());
                        assert_eq!(menu[0].color, k.c.border_strong);
                        for edge in [menu[0], k.elevation.input()[0]] {
                            assert!(edge.inset);
                            assert_eq!((edge.x, edge.y, edge.blur, edge.spread), (0., 0., 0., 1.));
                        }
                        assert_eq!(k.motion.control, Spring::NONE);
                        assert_eq!(k.motion.overlay, Spring::NONE);
                        assert_eq!(k.motion.disclosure, Spring::NONE);
                        assert_eq!(k.motion.hover, Some((Anim::INSTANT, Anim::INSTANT)));
                        assert_eq!(k.motion.press, k.motion.hover);
                    } else {
                        assert_eq!(panel.len(), 2);
                        assert_eq!(&menu[1..], panel.as_slice());
                        assert_eq!(k.motion.control.duration, 0.1);
                        assert_eq!(k.motion.overlay.duration, 0.2);
                    }
                }
            }
        }
    }
}

#[test]
fn environment_updates_reuse_the_scope_and_apply_rune_preferences() {
    let theme = rune_adwaita::theme();
    let scope = &theme.variant(false, false).card;
    let env = KitEnv::new(true)
        .increased_contrast(true)
        .text_scale(1.5)
        .hour_cycle(HourCycle::H12);
    let k = scope.kit(&env);
    assert!(k.is_increased_contrast());
    assert_eq!(k.ty.ui.size, 22.5);
    assert_eq!(k.hour_cycle(), HourCycle::H12);
    assert!(std::rc::Rc::ptr_eq(
        &k,
        &theme.clone().variant(false, false).card.kit(&env)
    ));
    assert_eq!(scope.kit(&KitEnv::new(true)).ty.ui.size, 15.0);
}

// This consumer has no dependency on the concrete theme's types.
struct App {
    theme: Theme,
    motion_override: Option<bool>,
    backdrop: bool,
    expanded: bool,
}

fn view(s: &App, cx: &mut Cx<App>) -> El {
    if let Some(reduced) = s.motion_override {
        cx.reduced_motion(reduced);
    }
    let style = s.theme.for_window(cx, s.backdrop);
    let body = cx.with_kit(&style.panel, |cx| {
        let k = cx.kit();
        let item = el()
            .key("item")
            .animate_layout()
            .size(if s.expanded { 100.0 } else { 20.0 }, 24.0)
            .fill(k.c.page)
            .opacity(if s.expanded { 1.0 } else { 0.25 })
            .motion(k.motion.disclosure);
        col()
            .child(item)
            .on_window_focus(|s: &mut App, focused, _| s.backdrop = !focused)
    });
    style.root(body)
}

#[test]
fn host_motion_and_app_override_control_first_frame_travel_and_opacity() {
    for (host, app, reduced) in [
        (false, None, false),
        (true, None, true),
        (true, Some(false), false),
        (false, Some(true), true),
    ] {
        let state = App {
            theme: rune_adwaita::theme(),
            motion_override: app,
            backdrop: false,
            expanded: false,
        };
        let mut rt = Runtime::new(state, view, (240.0, 120.0), Env::new(false, 1.0));
        rt.set_system_reduced_motion(host);
        rt.frame(0.0);
        rt.frame(1.0 / 60.0);
        rt.update(|s, tx| {
            s.expanded = true;
            tx.animated();
        });
        rt.frame(1.0 / 120.0);
        let item = || {
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("item"))
                .unwrap()
        };
        assert_eq!(rt.reduced_motion(), reduced);
        assert_eq!(item().rect[2] == 100.0, reduced, "host={host} app={app:?}");
        assert_eq!(item().opacity == 1.0, reduced, "host={host} app={app:?}");
        rt.window_focus(false);
        rt.frame(0.0);
        rt.settle_all();
        rt.frame(0.0);
        assert_eq!(
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("item"))
                .unwrap()
                .fill,
            hex("#f2f2f4")
        );
    }
}

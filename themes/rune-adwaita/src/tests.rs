use super::*;
use rune::{Color, Env, Key, KeyEvent, Runtime};
use rune_adwaita::{kit, tokens, tokens_for};

fn hex(s: &str) -> Color {
    rune::color::hex(s).unwrap()
}

fn click(rt: &mut Runtime<AppState>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("missing element key {key:?}"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    for _ in 0..8 {
        rt.frame(1.0 / 60.0);
    }
}

#[test]
fn tokens_match_canonical_adwaita_spec() {
    let light = tokens(false);
    let dark = tokens(true);

    // Window, navigation, and data-view surfaces
    assert_eq!(light.surface.window, hex("#fafafb"));
    assert_eq!(light.surface.panel, hex("#ebebed"));
    assert_eq!(light.surface.recessed, hex("#ffffff"));
    assert_eq!(dark.surface.window, hex("#222226"));
    assert_eq!(dark.surface.panel, hex("#2e2e32"));
    assert_eq!(dark.surface.recessed, hex("#1d1d20"));

    // Accent & focus
    assert_eq!(light.accent.fill, hex("#3584e4"));
    assert_eq!(dark.accent.fill, hex("#3584e4"));
    assert_eq!(light.border.focus, hex("#236bc2"));
    assert_eq!(dark.border.focus, hex("#91c1ff"));

    // Metrics & radii
    assert_eq!(light.metrics.header_height, 47.0);
    assert_eq!(light.metrics.control_height, 34.0);
    assert_eq!(light.metrics.padding_x, 17.0);
    assert_eq!(light.metrics.row_height, 38.0);
    assert_eq!(light.metrics.sidebar_width, 230.0);
    assert_eq!(light.radius.md, 9.0);
    assert_eq!(light.radius.lg, 12.0);
    assert_eq!(light.radius.window, 15.0);
    assert_eq!(light.border_metrics.focus_width, 2.0);

    // Backdrop adjustments preserve window base while dimming chrome and shifting sidebar
    let light_bd = tokens_for(false, true);
    assert_eq!(light_bd.with_backdrop(false), *light);
    assert_eq!(light_bd.surface.window, hex("#fafafb"));
    assert_eq!(light_bd.surface.panel, hex("#f2f2f4"));
    assert_eq!(light_bd.surface.selected, hex("#dfdfe1"));
    assert_eq!(light_bd.custom.header, hex("#fafafb"));
    assert_eq!(light_bd.header_fg(), hex("#969699"));

    let dark_bd = tokens_for(true, true);
    assert_eq!(dark_bd.surface.window, hex("#222226"));
    assert_eq!(dark_bd.surface.panel, hex("#28282c"));
    assert_eq!(dark_bd.surface.selected, hex("#3e3e41"));
    assert_eq!(dark_bd.custom.header, hex("#222226"));
    assert_eq!(dark_bd.header_fg(), hex("#919193"));

    // Neutral sidebar selection vs blue data-view selection
    assert_ne!(light.surface.selected, light.accent.subtle);
    assert_ne!(dark.surface.selected, dark.accent.subtle);
}

#[test]
fn kit_configures_adwaita_metrics() {
    for dark in [false, true] {
        let k = kit(dark);
        assert_eq!(k.dark, dark);
        assert!(k.elevation.raised.is_empty());
        let [edge, near, far] = k.elevation.floating.as_slice() else {
            panic!("expected a popover edge and two shadows")
        };
        assert_eq!((edge.spread, edge.color.a), (1., 0.05));
        assert_eq!(
            (near.y, near.blur, near.spread, near.color.a),
            (1., 5., 1., 0.09)
        );
        assert_eq!(
            (far.y, far.blur, far.spread, far.color.a),
            (2., 14., 3., 0.05)
        );
        let scaled = k.with_text_scale(18. / k.ty.body.size);
        assert!((32.0..=36.0).contains(&scaled.metrics.popup_row.unwrap().height));
        assert!(k.elevation.button_neutral.is_empty());
        assert!(k.elevation.button_contrast.is_empty());
        assert!(k.elevation.knob.is_empty());

        // Focus ring: 2px with 1px clearance
        let fr = k.metrics.focus_ring.expect("focus_ring metrics set");
        assert_eq!(fr.width, 2.0);
        assert_eq!(fr.offset, 1.0);

        // Regular button & field geometry
        let btn = k.metrics.button.expect("button metrics set").regular;
        assert_eq!(btn.height, 34.0);
        assert_eq!(btn.padding_x, 17.0);
        assert_eq!(btn.radius, 9.0);

        let field = k.metrics.field.expect("field metrics set");
        assert_eq!(field.height, 34.0);
        assert_eq!(field.padding_x, 9.0);
        assert_eq!(field.radius, 9.0);
    }
}

#[test]
fn all_scenes_render_cleanly_headless() {
    let spec = app_spec();
    assert_eq!(spec.scenes.len(), 6);
    for (name, setup) in spec.scenes {
        let mut s = AppState::default();
        setup(&mut s);
        let size = match s.surface {
            Surface::Gallery => (1112.0, 1460.0),
            Surface::ContextOnly => (960.0, 480.0),
        };
        let mut rt = Runtime::new(s, view, size, Env::new(false, 1.0));
        rt.frame(0.0);
        assert!(
            !rt.instances.is_empty(),
            "scene {name} should emit painted instances"
        );
    }
}

#[test]
fn context_window_interactions_and_backdrop_surfaces() {
    let mut rt = Runtime::new(
        AppState::default(),
        view,
        (1112.0, 1460.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    // Toggle dark mode via segmented control
    assert!(!rt.state.dark);
    click(&mut rt, "mode-toggle-seg-1");
    assert!(rt.state.dark);

    // Toggle unfocused window backdrop
    assert!(!rt.state.unfocused);
    click(&mut rt, "toggle-unfocused");
    assert!(rt.state.unfocused);

    // Switch back to light focused
    click(&mut rt, "mode-toggle-seg-0");
    click(&mut rt, "toggle-unfocused");
    assert!(!rt.state.dark && !rt.state.unfocused);

    // Sidebar navigation selection
    click(&mut rt, "ctx-nav-1");
    assert_eq!(rt.state.selected_nav, 1);

    // Favorite & Play toggles
    click(&mut rt, "ctx-favorite");
    assert!(rt.state.favorite);
    click(&mut rt, "ctx-play");
    assert!(rt.state.playing);

    // Inspector tabs: Details -> Audio -> Notes
    click(&mut rt, "ctx-tabs-seg-1");
    assert_eq!(rt.state.inspector_tab, 1);
    click(&mut rt, "ctx-tabs-seg-2");
    assert_eq!(rt.state.inspector_tab, 2);
    click(&mut rt, "ctx-tabs-seg-0");
    assert_eq!(rt.state.inspector_tab, 0);

    // Keep offline switch
    assert!(rt.state.keep_offline);
    click(&mut rt, "ctx-keep-offline");
    assert!(!rt.state.keep_offline);

    // Collapse and restore sidebar
    click(&mut rt, "ctx-collapse");
    assert!(rt.state.sidebar_collapsed);
    assert!(rt.find("ctx-sidebar").is_none());
    click(&mut rt, "ctx-collapse");
    assert!(!rt.state.sidebar_collapsed);
    assert!(rt.find("ctx-sidebar").is_some());
}

#[test]
fn gallery_controls_and_keyboard_navigation_work() {
    let mut rt = Runtime::new(
        AppState::default(),
        view,
        (1112.0, 1460.0),
        Env::new(false, 1.0),
    );
    rt.frame(0.0);

    // Buttons (enabled vs disabled)
    click(&mut rt, "btn-save");
    assert_eq!(rt.state.last_action, "Save");
    click(&mut rt, "btn-delete");
    assert_eq!(rt.state.last_action, "Delete");
    click(&mut rt, "btn-apply");
    assert_eq!(
        rt.state.last_action, "Delete",
        "disabled Apply button must not fire"
    );

    // Segmented view mode
    click(&mut rt, "view-mode-seg-2");
    assert_eq!(rt.state.view_mode, 2);

    // Spinbox increment & decrement with floor at 1
    assert_eq!(rt.state.take, 3);
    click(&mut rt, "input-take-inc");
    assert_eq!(rt.state.take, 4);
    for _ in 0..5 {
        click(&mut rt, "input-take-dec");
    }
    assert_eq!(rt.state.take, 1);

    // File name validation starts invalid ("River/03") and clears once slash is removed
    assert!(rt.state.file_name_invalid());
    rt.state.file_name_edit = rune::TextEdit::new("River_03");
    rt.frame(1.0 / 60.0);
    assert!(!rt.state.file_name_invalid());

    // Checkboxes (unchecked, checked, indeterminate -> checked) & switch
    click(&mut rt, "check-trim");
    assert!(rt.state.trim);
    click(&mut rt, "check-fade");
    assert!(!rt.state.fade);
    assert!(rt.state.tracks_mixed);
    click(&mut rt, "check-tracks");
    assert!(!rt.state.tracks_mixed && rt.state.tracks_checked);
    click(&mut rt, "switch-loop");
    assert!(!rt.state.loop_enabled);

    // Radio group (Mono selectable, Surround disabled)
    click(&mut rt, "radio-mono");
    assert_eq!(rt.state.channels, 1);
    click(&mut rt, "radio-surround");
    assert_eq!(rt.state.channels, 1, "disabled radio item must not select");

    // Menu bar switching and Escape dismissal
    assert_eq!(rt.state.open_menu, Some(0));
    click(&mut rt, "menu-trigger-1");
    assert_eq!(rt.state.open_menu, Some(1));
    assert!(rt.find("menu-undo").is_some());
    assert!(on_key(
        &mut rt.state,
        &KeyEvent::from(Key::Escape),
        &mut rune::Tx::default()
    ));
    rt.frame(1.0 / 60.0);
    assert_eq!(rt.state.open_menu, None);

    // Data table row selection
    assert_eq!(rt.state.selected_table_row, 1);
    click(&mut rt, "table-row-2");
    assert_eq!(rt.state.selected_table_row, 2);
}

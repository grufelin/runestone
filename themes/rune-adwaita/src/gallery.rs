//! Full Adwaita widget gallery + scene dispatcher matching `kits/adwaita/gallery/index.html`.

use rune::{
    Align, Color, Cx, El, Key, KeyEvent, ScrollSpec, TextEdit, Tx, col, el, icon, row, spacer, text,
};
use rune_kit::{
    Checkbox, ControlSize, Kit, Progress, RadioItem, ScrollBar, ScrollBarStyle, SelectState,
    Switch, TextArea, TextInput, headless,
};

use crate::context_window::framed_context_window;
use rune_adwaita::icons;
use rune_adwaita::tokens::{AdwaitaTokens, tokens};
use rune_adwaita::widgets::{
    SegmentSpec, adwaita_slider, alert_dialog_card, body_medium_style, body_style,
    caption_bold_style, caption_style, danger_button, disabled_button, flat_button,
    flat_icon_button, heading_style, mono_style, neutral_button, notice_banner, primary_button,
    segmented_group, spinbox, title_style,
};
use runestone::theme::Theme;
use rune_kit::KitEnv;

/// Which top-level surface to render (full gallery or standalone context window for preview diffing).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Surface {
    #[default]
    Gallery,
    ContextOnly,
}

/// Interactive state for the Adwaita gallery and mock desktop context window.
pub struct AppState {
    theme: Theme,
    pub surface: Surface,
    pub dark: bool,
    pub unfocused: bool,
    // Mock desktop context window
    pub sidebar_collapsed: bool,
    pub search: TextEdit,
    pub selected_nav: usize,
    pub favorite: bool,
    pub playing: bool,
    pub inspector_tab: usize,
    pub recording_title: TextEdit,
    pub collection: String,
    pub collection_select: SelectState,
    pub keep_offline: bool,
    pub context_notes: TextEdit,
    pub status_message: String,
    // Gallery controls
    pub view_mode: usize,
    pub name_edit: TextEdit,
    pub take: i32,
    pub file_name_edit: TextEdit,
    pub notes_edit: TextEdit,
    pub trim: bool,
    pub fade: bool,
    pub tracks_mixed: bool,
    pub tracks_checked: bool,
    pub loop_enabled: bool,
    pub channels: usize,
    pub gain: f32,
    pub export_progress: f32,
    // Navigation & data
    pub open_menu: Option<usize>,
    pub auto_save: bool,
    pub show_sidebar_opt: bool,
    pub compact_rows_opt: bool,
    pub selected_table_row: usize,
    pub last_action: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            theme: rune_adwaita::theme(),
            surface: Surface::Gallery,
            dark: false,
            unfocused: false,
            sidebar_collapsed: false,
            search: TextEdit::new(""),
            selected_nav: 0,
            favorite: false,
            playing: false,
            inspector_tab: 0,
            recording_title: TextEdit::new("Morning ferry"),
            collection: "Field notes".into(),
            collection_select: SelectState::default(),
            keep_offline: true,
            context_notes: TextEdit::new("Dockside, just before the first departure."),
            status_message: "Saved locally".into(),
            view_mode: 0,
            name_edit: TextEdit::new("River crossing"),
            take: 3,
            file_name_edit: TextEdit::new("River/03"),
            notes_edit: TextEdit::new("Wind from the east."),
            trim: false,
            fade: true,
            tracks_mixed: true,
            tracks_checked: false,
            loop_enabled: true,
            channels: 0,
            gain: 42.0,
            export_progress: 0.68,
            open_menu: Some(0),
            auto_save: true,
            show_sidebar_opt: true,
            compact_rows_opt: false,
            selected_table_row: 1,
            last_action: String::new(),
        }
    }
}

impl AppState {
    pub fn file_name_invalid(&self) -> bool {
        let v = &self.file_name_edit.text;
        v.is_empty() || v.contains('/')
    }
}

const RECORDINGS: &[(&str, &str)] = &[
    ("Harbor", "02:13"),
    ("Ferry", "03:12"),
    ("Steps", "01:42"),
    ("Railway", "04:05"),
    ("Pier", "02:54"),
    ("Market", "03:51"),
    ("Station", "01:28"),
    ("Rooftop", "05:18"),
    ("Tunnel", "03:23"),
];

/// Handles global keyboard shortcuts (Escape dismisses the gallery's open menu panel).
pub fn on_key(s: &mut AppState, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    if ev.key == Key::Escape && s.open_menu.is_some() {
        s.open_menu = None;
        return true;
    }
    false
}

/// Top-level Rune view function for the Adwaita gallery and context window scenes.
pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    let t = tokens(s.dark);
    // Gallery scenes pin their own scheme, independent of the host.
    let mut env = KitEnv::of(cx);
    env.dark = s.dark;
    let theme = s.theme.for_window(cx, s.unfocused);
    let mut overlays = Vec::new();
    let context = framed_context_window(s, theme, &env, &mut overlays);

    let body = match s.surface {
        Surface::ContextOnly => col()
            .key("context-scene-root")
            .w_full()
            .h_full()
            .fill(t.custom.canvas)
            .child(context),
        Surface::Gallery => gallery_root(
            s,
            t,
            &theme.window.kit(&env),
            context,
            theme.chrome(&env).scroll_bar,
        ),
    };

    theme.root(rune_kit::root(body, overlays))
}

fn gallery_root(
    s: &AppState,
    t: &AdwaitaTokens,
    k: &Kit,
    context: El,
    sb_style: ScrollBarStyle,
) -> El {
    let page = col()
        .key("gallery-main")
        .w_full()
        .max_w(1112.0)
        .px(36.0)
        .pt(28.0)
        .pb(40.0)
        .child(gallery_header(s, t, k))
        .child(context)
        .child(foundations_section(t))
        .child(lower_grid(s, t, k));

    col()
        .key("gallery-viewport")
        .w_full()
        .h_full()
        .fill(t.surface.window)
        .items_center()
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(page)
        .scroll_bar_styled(sb_style)
}

fn gallery_header(s: &AppState, t: &AdwaitaTokens, k: &Kit) -> El {
    let logo = row()
        .size(44.0, 44.0)
        .center()
        .radius(t.radius.lg)
        .fill(t.accent.fill)
        .child(icon(&icons::WAVE, 28.0).color(t.fg.on_accent).a11y_hidden());

    let unfocused_toggle = row()
        .gap(t.metrics.gap)
        .center_y()
        .mr(12.0)
        .child(
            Switch::new(s.unfocused)
                .label("Unfocused window")
                .hide_label()
                .on_toggle(|s: &mut AppState| s.unfocused = !s.unfocused)
                .build(k)
                .key("toggle-unfocused"),
        )
        .child(
            text("Unfocused window")
                .font(body_style(t))
                .color(t.fg.primary),
        );

    let mode_toggle = segmented_group(
        "mode-toggle",
        "Color scheme",
        &[
            SegmentSpec {
                label: "Light",
                icon: Some(&icons::SUN),
            },
            SegmentSpec {
                label: "Dark",
                icon: Some(&icons::MOON),
            },
        ],
        usize::from(s.dark),
        None,
        false,
        t,
        k,
        |s: &mut AppState, i, _| s.dark = i == 1,
    );

    row()
        .key("gallery-header")
        .w_full()
        .mb(24.0)
        .gap(12.0)
        .center_y()
        .child(logo)
        .child(text("Adwaita").font(title_style(t)).color(t.fg.primary))
        .child(
            text("Desktop controls")
                .font(body_style(t))
                .color(t.fg.secondary)
                .pt(4.0)
                .grow(1.0),
        )
        .child(unfocused_toggle)
        .child(mode_toggle)
}

fn foundations_section(t: &AdwaitaTokens) -> El {
    let swatches_data: [(&str, Color, &str); 9] = [
        ("Window", t.surface.window, t.hex.window),
        ("Panel", t.surface.panel, t.hex.panel),
        ("Recessed", t.surface.recessed, t.hex.recessed),
        ("Control", t.surface.control, t.hex.control),
        ("Elevated", t.surface.elevated, t.hex.elevated),
        ("Accent", t.accent.fill, t.hex.accent),
        ("Success", t.status.success, t.hex.success),
        ("Warning", t.status.warning, t.hex.warning),
        ("Danger", t.status.danger, t.hex.danger),
    ];

    let mut swatches = el()
        .key("foundations-swatches")
        .w_full()
        .equal_columns(9)
        .gap(10.0);
    for (name, color, hex) in swatches_data {
        swatches = swatches.child(
            col()
                .child(
                    el().w_full()
                        .h(50.0)
                        .radius(t.radius.md)
                        .fill(color)
                        .border(t.border_metrics.width, t.border.default)
                        .mb(5.0),
                )
                .child(text(name).font(caption_bold_style(t)).color(t.fg.primary))
                .child(text(hex).font(mono_style(t)).color(t.fg.secondary)),
        );
    }

    let type_row = row()
        .key("foundations-type")
        .w_full()
        .gap(30.0)
        .items_end()
        .mt(18.0)
        .pb(20.0)
        .child(text("Title 26").font(title_style(t)).color(t.fg.primary))
        .child(
            text("Heading 20")
                .font(heading_style(t))
                .color(t.fg.primary),
        )
        .child(text("Body 15").font(body_style(t)).color(t.fg.primary))
        .child(
            text("Caption 12")
                .font(caption_style(t))
                .color(t.fg.secondary),
        )
        .child(text("Mono 12").font(mono_style(t)).color(t.fg.secondary));

    col()
        .key("section-foundations")
        .w_full()
        .mt(28.0)
        .child(
            text("Foundations")
                .font(heading_style(t))
                .color(t.fg.primary)
                .mb(16.0),
        )
        .child(swatches)
        .child(type_row)
        .child(
            el().w_full()
                .h(t.border_metrics.width)
                .fill(t.border.default),
        )
}

fn lower_grid(s: &AppState, t: &AdwaitaTokens, k: &Kit) -> El {
    let left = col()
        .w_full()
        .gap(28.0)
        .child(actions_section(s, t, k))
        .child(inputs_section(s, t, k));
    let right = col()
        .w_full()
        .gap(28.0)
        .child(navigation_section(s, t, k))
        .child(feedback_section(t, k));

    el().key("gallery-grid")
        .w_full()
        .mt(28.0)
        .equal_columns(2)
        .gap(48.0)
        .child(left)
        .child(right)
}

fn actions_section(s: &AppState, t: &AdwaitaTokens, k: &Kit) -> El {
    let row1 = row()
        .w_full()
        .gap(12.0)
        .center_y()
        .child(
            primary_button("Save", t)
                .on_press(|s: &mut AppState| s.last_action = "Save".into())
                .build(k)
                .key("btn-save"),
        )
        .child(
            neutral_button("Cancel", t)
                .on_press(|s: &mut AppState| s.last_action = "Cancel".into())
                .build(k)
                .key("btn-cancel"),
        )
        .child(
            danger_button("Delete", t)
                .on_press(|s: &mut AppState| s.last_action = "Delete".into())
                .build(k)
                .key("btn-delete"),
        )
        .child(disabled_button("Apply", t).build(k).key("btn-apply"))
        .child(
            flat_icon_button(&icons::GEAR, "Settings", t)
                .on_press(|s: &mut AppState| s.last_action = "Settings".into())
                .build(k)
                .key("btn-settings"),
        );

    let seg = segmented_group(
        "view-mode",
        "View mode",
        &[
            SegmentSpec {
                label: "List",
                icon: None,
            },
            SegmentSpec {
                label: "Grid",
                icon: None,
            },
            SegmentSpec {
                label: "Timeline",
                icon: None,
            },
        ],
        s.view_mode,
        None,
        false,
        t,
        k,
        |s: &mut AppState, i, _| s.view_mode = i,
    );

    let row2 = row().w_full().gap(12.0).center_y().child(seg).child(
        flat_button("Add track", t)
            .icon(&icons::PLUS)
            .on_press(|s: &mut AppState| s.last_action = "Add track".into())
            .build(k)
            .key("btn-add-track"),
    );

    col()
        .key("section-actions")
        .w_full()
        .child(
            text("Actions")
                .font(heading_style(t))
                .color(t.fg.primary)
                .mb(16.0),
        )
        .child(col().w_full().gap(16.0).child(row1).child(row2))
}

fn inputs_section(s: &AppState, t: &AdwaitaTokens, k: &Kit) -> El {
    let field_label =
        |label: &'static str| text(label).font(body_medium_style(t)).color(t.fg.primary);

    let name_field = col().w_full().gap(4.0).child(field_label("Name")).child(
        TextInput::new(&s.name_edit)
            .label("Name")
            .width(None)
            .on_edit(|s: &mut AppState| &mut s.name_edit)
            .build(k)
            .key("input-name"),
    );

    let take_field = col()
        .w_full()
        .gap(4.0)
        .child(field_label("Take"))
        .child(spinbox(
            "input-take",
            s.take,
            t,
            k,
            |s: &mut AppState| s.take = (s.take - 1).max(1),
            |s: &mut AppState| s.take += 1,
        ));

    let invalid = s.file_name_invalid();
    let mut file_col = col()
        .w_full()
        .gap(4.0)
        .child(field_label("File name"))
        .child(
            TextInput::new(&s.file_name_edit)
                .label("File name")
                .invalid(invalid)
                .width(None)
                .on_edit(|s: &mut AppState| &mut s.file_name_edit)
                .build(k)
                .key("input-filename"),
        );
    // Keep validation text beside an invalid entry even during keyboard focus.
    file_col = file_col.child(
        text("Remove the slash.")
            .font(caption_style(t))
            .color(t.custom.error_text)
            .opacity(if invalid { 1.0 } else { 0.0 })
            .key("input-filename-error"),
    );

    let notes_field = col().w_full().gap(4.0).child(field_label("Notes")).child(
        TextArea::new(&s.notes_edit)
            .label("Notes")
            .width(None)
            .rows(2)
            .on_edit(|s: &mut AppState| &mut s.notes_edit)
            .build(k)
            .key("input-notes"),
    );

    let fields_grid = col()
        .w_full()
        .gap(10.0)
        .child(
            el().w_full()
                .equal_columns(2)
                .gap(16.0)
                .child(name_field)
                .child(take_field),
        )
        .child(
            el().w_full()
                .equal_columns(2)
                .gap(16.0)
                .child(file_col)
                .child(notes_field),
        );

    let checks_row = row()
        .w_full()
        .mt(16.0)
        .gap(22.0)
        .center_y()
        .child(
            Checkbox::new(s.trim)
                .label("Trim")
                .on_toggle(|s: &mut AppState| s.trim = !s.trim)
                .build(k)
                .key("check-trim"),
        )
        .child(
            Checkbox::new(s.fade)
                .label("Fade")
                .on_toggle(|s: &mut AppState| s.fade = !s.fade)
                .build(k)
                .key("check-fade"),
        )
        .child(
            Checkbox::new(s.tracks_checked)
                .indeterminate(s.tracks_mixed)
                .label("Tracks")
                .on_toggle(|s: &mut AppState| {
                    if s.tracks_mixed {
                        s.tracks_mixed = false;
                        s.tracks_checked = true;
                    } else {
                        s.tracks_checked = !s.tracks_checked;
                    }
                })
                .build(k)
                .key("check-tracks"),
        )
        .child(
            row()
                .gap(t.metrics.gap)
                .center_y()
                .child(
                    Switch::new(s.loop_enabled)
                        .label("Loop")
                        .hide_label()
                        .on_toggle(|s: &mut AppState| s.loop_enabled = !s.loop_enabled)
                        .build(k)
                        .key("switch-loop"),
                )
                .child(text("Loop").font(body_style(t)).color(t.fg.primary)),
        );

    let radio_row = row()
        .key("radio-channels")
        .role("radiogroup")
        .label("Channels")
        .focus_group()
        .w_full()
        .mt(16.0)
        .gap(22.0)
        .center_y()
        .child(
            RadioItem::new("Stereo", s.channels == 0)
                .on_select(|s: &mut AppState| s.channels = 0)
                .build(k)
                .key("radio-stereo"),
        )
        .child(
            RadioItem::new("Mono", s.channels == 1)
                .on_select(|s: &mut AppState| s.channels = 1)
                .build(k)
                .key("radio-mono"),
        )
        .child(
            RadioItem::new("Surround", s.channels == 2)
                .disabled(true)
                .build(k)
                .key("radio-surround"),
        );

    let gain_row = row()
        .w_full()
        .mt(16.0)
        .gap(t.metrics.gap)
        .center_y()
        .child(text("Gain").font(body_style(t)).color(t.fg.primary).w(58.0))
        .child(row().grow(1.0).child(adwaita_slider(
            "slider-gain",
            "Gain",
            s.gain,
            0.0..=100.0,
            t,
            k,
            |s: &mut AppState, val, _| s.gain = val,
        )))
        .child(
            text(format!("{}%", s.gain.round() as i32))
                .font(body_style(t))
                .color(t.fg.primary)
                .align(Align::End)
                .w(44.0)
                .key("gain-output"),
        );

    let export_row = row()
        .w_full()
        .mt(16.0)
        .gap(t.metrics.gap)
        .center_y()
        .child(
            text("Export")
                .font(body_style(t))
                .color(t.fg.primary)
                .w(58.0),
        )
        .child(
            row().grow(1.0).child(
                Progress::new(Some(s.export_progress))
                    .build(k)
                    .label("Export")
                    .key("progress-export"),
            ),
        )
        .child(
            text(format!("{}%", (s.export_progress * 100.0).round() as i32))
                .font(body_style(t))
                .color(t.fg.primary)
                .align(Align::End)
                .w(44.0),
        );

    col()
        .key("section-inputs")
        .w_full()
        .child(
            text("Inputs and selection")
                .font(heading_style(t))
                .color(t.fg.primary)
                .mb(16.0),
        )
        .child(fields_grid)
        .child(checks_row)
        .child(radio_row)
        .child(gain_row)
        .child(export_row)
}

fn navigation_section(s: &AppState, t: &AdwaitaTokens, k: &Kit) -> El {
    let menu_names = ["File", "Edit", "View"];
    let mut menubar = row().key("gallery-menus").gap(2.0).mb(4.0).center_y();
    for (idx, name) in menu_names.iter().enumerate() {
        let expanded = s.open_menu == Some(idx);
        let mut visual = row()
            .key(format!("menu-trigger-{idx}"))
            .h(t.metrics.control_height)
            .px(12.0)
            .center()
            .radius(t.radius.md)
            .focus_ring(t.border_metrics.focus_width, 1.0, t.border.focus)
            .child(
                text(*name)
                    .font(body_style(t))
                    .color(t.fg.primary)
                    .a11y_hidden(),
            );
        if expanded {
            visual = visual.fill(t.surface.control_active);
        } else {
            visual = k.interactive_with(visual, t.surface.control_hover, t.surface.control_active);
        }
        let btn = headless::Button::new(visual)
            .label(*name)
            .expanded(expanded)
            .on_press(move |s: &mut AppState| {
                s.open_menu = if s.open_menu == Some(idx) {
                    None
                } else {
                    Some(idx)
                };
            })
            .build();
        menubar = menubar.child(btn);
    }

    let left_slot = match s.open_menu {
        Some(idx) => popup_menu_panel(s, idx, t, k),
        None => el().w_full().key("popup-closed"),
    };

    let data_grid = el()
        .w_full()
        .equal_columns(2)
        .gap(14.0)
        .items_start()
        .child(left_slot)
        .child(recordings_table(s, t, k));

    col()
        .key("section-navigation")
        .w_full()
        .child(
            text("Navigation and data")
                .font(heading_style(t))
                .color(t.fg.primary)
                .mb(16.0),
        )
        .child(menubar)
        .child(data_grid)
}

fn popup_menu_panel(s: &AppState, menu_idx: usize, t: &AdwaitaTokens, k: &Kit) -> El {
    let menu_item =
        |key: &'static str, label: &'static str, shortcut: &'static str, disabled: bool| {
            let fg = if disabled {
                t.fg.disabled
            } else {
                t.fg.primary
            };
            let sc_fg = if disabled {
                t.fg.disabled
            } else {
                t.fg.secondary
            };
            let mut visual = row()
                .key(key)
                .w_full()
                .h(t.metrics.control_height)
                .px(12.0)
                .gap(t.metrics.gap)
                .center_y()
                .radius(t.radius.md)
                .focus_ring(t.border_metrics.focus_width, 1.0, t.border.focus)
                .child(text(label).font(body_style(t)).color(fg).a11y_hidden())
                .child(spacer())
                .child(
                    text(shortcut)
                        .font(mono_style(t))
                        .color(sc_fg)
                        .a11y_hidden(),
                );
            if !disabled {
                visual =
                    k.interactive_with(visual, t.surface.control_hover, t.surface.control_active);
            }
            headless::Button::new(visual)
                .label(label)
                .disabled(disabled)
                .on_press(move |s: &mut AppState| {
                    s.last_action = label.into();
                    s.open_menu = None;
                })
                .build()
        };

    let menu_check =
        |key: &'static str, label: &'static str, checked: bool, on_toggle: fn(&mut AppState)| {
            let cb = Checkbox::new(checked)
                .label(label)
                .on_toggle(on_toggle)
                .build(k)
                .key(key);
            k.interactive_with(
                row()
                    .w_full()
                    .h(t.metrics.control_height)
                    .px(12.0)
                    .center_y()
                    .radius(t.radius.md)
                    .child(cb),
                t.surface.control_hover,
                t.surface.control_active,
            )
        };

    let divider = || {
        el().w_full()
            .h(t.border_metrics.width)
            .my(t.metrics.gap)
            .fill(t.border.default)
    };

    let mut panel = col()
        .key("gallery-popup")
        .w_full()
        .padding(t.metrics.gap)
        .radius(t.radius.window)
        .fill(t.surface.elevated)
        .border(t.border_metrics.width, t.border.default);

    match menu_idx {
        0 => {
            panel = panel
                .child(menu_item("menu-new-track", "New track", "Ctrl+N", false))
                .child(menu_item("menu-import", "Import…", "Ctrl+O", false))
                .child(divider())
                .child(menu_check("menu-autosave", "Auto-save", s.auto_save, |s| {
                    s.auto_save = !s.auto_save;
                }))
                .child(menu_item("menu-export", "Export…", "Ctrl+E", true));
        }
        1 => {
            panel = panel
                .child(menu_item("menu-undo", "Undo", "Ctrl+Z", false))
                .child(menu_item("menu-redo", "Redo", "Ctrl+Y", false));
        }
        _ => {
            panel = panel
                .child(menu_check(
                    "menu-show-sidebar",
                    "Show sidebar",
                    s.show_sidebar_opt,
                    |s| s.show_sidebar_opt = !s.show_sidebar_opt,
                ))
                .child(menu_check(
                    "menu-compact-rows",
                    "Compact rows",
                    s.compact_rows_opt,
                    |s| s.compact_rows_opt = !s.compact_rows_opt,
                ));
        }
    }

    panel
}

fn recordings_table(s: &AppState, t: &AdwaitaTokens, k: &Kit) -> El {
    let header = row()
        .w_full()
        .pl(10.0)
        .pr(18.0)
        .py(5.0)
        .fill(t.surface.panel)
        .child(
            text("Recording")
                .font(caption_bold_style(t))
                .color(t.fg.primary)
                .grow(1.0),
        )
        .child(
            text("Length")
                .font(caption_bold_style(t))
                .color(t.fg.primary)
                .align(Align::End),
        );

    let mut body_rows = col().w_full();
    for (idx, (name, len)) in RECORDINGS.iter().enumerate() {
        let selected = s.selected_table_row == idx;
        let row_py = if s.compact_rows_opt { 2.0 } else { 4.0 };
        let mut r = row()
            .key(format!("table-row-{idx}"))
            .w_full()
            .pl(10.0)
            .pr(18.0)
            .py(row_py)
            .center_y()
            .focus_ring(t.border_metrics.focus_width, -2.0, t.border.focus)
            .child(
                text(*name)
                    .font(body_style(t))
                    .color(t.fg.primary)
                    .grow(1.0)
                    .a11y_hidden(),
            )
            .child(
                text(*len)
                    .font(body_style(t))
                    .color(t.fg.primary)
                    .align(Align::End)
                    .a11y_hidden(),
            );
        r = if selected {
            // Data view selection uses 25% blue accent subtle tint (`spec.md`).
            r.fill(t.accent.subtle)
        } else {
            k.interactive_with(r, t.surface.control, t.surface.control_active)
        };
        let row_btn = headless::Button::new(r)
            .label(format!("{name}, {len}"))
            .on_press(move |s: &mut AppState| s.selected_table_row = idx)
            .build();
        body_rows = body_rows.child(row_btn);
    }

    let sb_style = ScrollBarStyle::native(t.border.strong, t.fg.muted)
        .width(t.metrics.scrollbar_width)
        .inside()
        .always_visible();

    let scroller = col()
        .key("table-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(body_rows)
        .scroll_bar_styled(sb_style);

    col()
        .key("gallery-table")
        .w_full()
        .h(175.0)
        .radius(t.radius.lg)
        .fill(t.surface.recessed)
        .border(t.border_metrics.width, t.border.default)
        .clip_rounded(t.radius.lg)
        .child(header)
        .child(scroller)
}

fn feedback_section(t: &AdwaitaTokens, k: &Kit) -> El {
    let notice = notice_banner(
        &icons::INFO,
        "Two recordings are waiting to sync.",
        "Offline",
        t,
    );

    let cancel_btn = neutral_button("Cancel", t)
        .control_size(ControlSize::Large)
        .on_press(|s: &mut AppState| s.last_action = "Dialog cancel".into())
        .build(k)
        .key("dialog-cancel");
    let delete_btn = danger_button("Delete", t)
        .control_size(ControlSize::Large)
        .on_press(|s: &mut AppState| s.last_action = "Dialog delete".into())
        .build(k)
        .key("dialog-delete");

    let stage = col()
        .key("dialog-stage")
        .w_full()
        .padding(18.0)
        .radius(t.radius.window)
        .fill(t.custom.canvas)
        .items_center()
        .child(alert_dialog_card(
            "Delete recording?",
            "“Morning ferry” will be removed from this library.",
            cancel_btn,
            delete_btn,
            t,
        ));

    col()
        .key("section-feedback")
        .w_full()
        .child(
            text("Chrome and feedback")
                .font(heading_style(t))
                .color(t.fg.primary)
                .mb(16.0),
        )
        .child(col().w_full().gap(12.0).child(notice).child(stage))
}

//! Mock desktop context window reproducing `kits/adwaita/previews/context*.png` in light, dark,
//! and unfocused (backdrop) states.

use rune::{Align, Color, El, col, el, icon, row, spacer, text};
use rune_kit::{Kit, Switch, TextArea, TextInput, headless};

use crate::gallery::AppState;
use rune_adwaita::icons;
use rune_adwaita::tokens::AdwaitaTokens;
use rune_adwaita::widgets::{
    SegmentSpec, adwaita_select, body_bold_style, body_style, caption_bold_style, caption_style,
    card_row, grouped_card, header_close_button, header_icon_button, mono_style, segmented_group,
};
use runestone::theme::WindowTheme;
use rune_kit::KitEnv;

struct NavItem {
    id: usize,
    label: &'static str,
    icon: &'static rune::Icon,
    count: Option<&'static str>,
}

const PRIMARY_NAV: &[NavItem] = &[
    NavItem {
        id: 0,
        label: "All recordings",
        icon: &icons::WAVE,
        count: Some("24"),
    },
    NavItem {
        id: 1,
        label: "Favorites",
        icon: &icons::STAR,
        count: Some("6"),
    },
    NavItem {
        id: 2,
        label: "Recent",
        icon: &icons::CLOCK,
        count: None,
    },
];

const COLLECTION_NAV: &[NavItem] = &[
    NavItem {
        id: 3,
        label: "Field notes",
        icon: &icons::FOLDER,
        count: None,
    },
    NavItem {
        id: 4,
        label: "Interviews",
        icon: &icons::FOLDER,
        count: None,
    },
    NavItem {
        id: 5,
        label: "Room tones",
        icon: &icons::FOLDER,
        count: None,
    },
];

const COLLECTIONS: &[&str] = &["Field notes", "Interviews", "Room tones"];

/// Renders the mock desktop context window framed inside Adwaita's flat canvas surround.
pub fn framed_context_window(
    s: &AppState,
    theme: &WindowTheme,
    env: &KitEnv,
    overlays: &mut Vec<El>,
) -> El {
    let t = rune_adwaita::tokens_for(env.dark, s.unfocused);
    col()
        .key("context-surround")
        .w_full()
        .padding(30.0)
        .radius(t.radius.window)
        .fill(t.custom.canvas)
        .child(context_window(s, &t, theme, env, overlays))
}

/// Renders the Adwaita split-view desktop window itself (sidebar + inspector pane + footer).
fn context_window(
    s: &AppState,
    t: &AdwaitaTokens,
    theme: &WindowTheme,
    env: &KitEnv,
    overlays: &mut Vec<El>,
) -> El {
    let mut win = row()
        .key("context-window")
        .w_full()
        .min_h(410.0)
        .radius(t.radius.window)
        .fill(t.surface.window)
        .border(t.border_metrics.width, t.border.strong)
        .clip_rounded(t.radius.window);

    if !s.sidebar_collapsed {
        win = win
            .child(sidebar(
                s,
                t,
                &theme.panel.kit(env),
                &theme.recessed.kit(env),
            ))
            .child(
                el().w(t.border_metrics.width)
                    .h_full()
                    .fill(t.border.default),
            );
    }

    win.child(article(
        s,
        t,
        &theme.window.kit(env),
        &theme.card.kit(env),
        overlays,
    ))
}

fn sidebar(s: &AppState, t: &AdwaitaTokens, k: &Kit, search_kit: &Kit) -> El {
    let filter = s.search.text.trim().to_ascii_lowercase();
    let matches = |label: &str| filter.is_empty() || label.to_ascii_lowercase().contains(&filter);

    let header = row()
        .key("sidebar-headerbar")
        .w_full()
        .h(t.metrics.header_height)
        .px(7.0)
        .gap(t.metrics.gap)
        .center_y()
        .child(
            header_icon_button(&icons::PLUS, "Add recording", t)
                .on_press(|s: &mut AppState| s.status_message = "Ready to record".into())
                .build(k)
                .key("ctx-add-recording"),
        )
        .child(
            text("Library")
                .font(body_bold_style(t))
                .color(t.header_fg())
                .align(Align::Center)
                .grow(1.0),
        )
        .child(
            header_icon_button(&icons::MENU, "Library menu", t)
                .on_press(|s: &mut AppState| s.status_message = "Library menu opened".into())
                .build(k)
                .key("ctx-library-menu"),
        );

    let search = row().w_full().px(12.0).py(8.0).child(
        TextInput::new(&s.search)
            .leading_icon(&icons::SEARCH)
            .leading_icon_size(t.metrics.icon_size)
            .placeholder("Search library")
            .label("Search library")
            .width(None)
            .on_edit(|s: &mut AppState| &mut s.search)
            .build(search_kit)
            .key("ctx-search"),
    );

    let mut nav = col().key("ctx-nav").w_full().px(t.metrics.gap).pb(14.0);
    for item in PRIMARY_NAV {
        if matches(item.label) {
            nav = nav.child(nav_row(item, s.selected_nav == item.id, t, k));
        }
    }

    let any_collection = COLLECTION_NAV.iter().any(|item| matches(item.label));
    if any_collection {
        nav = nav.child(
            text("Collections")
                .font(caption_bold_style(t))
                .color(t.fg.secondary)
                .mt(t.metrics.panel_padding)
                .mb(t.metrics.gap)
                .mx(12.0),
        );
        for item in COLLECTION_NAV {
            if matches(item.label) {
                nav = nav.child(nav_row(item, s.selected_nav == item.id, t, k));
            }
        }
    }

    col()
        .key("ctx-sidebar")
        .w(t.metrics.sidebar_width)
        .h_full()
        .fill(t.surface.panel)
        .child(header)
        .child(search)
        .child(nav)
}

fn nav_row(item: &NavItem, selected: bool, t: &AdwaitaTokens, k: &Kit) -> El {
    let fg = if selected {
        t.fg.on_selected
    } else {
        t.fg.primary
    };
    let mut visual = row()
        .key(format!("ctx-nav-{}", item.id))
        .w_full()
        .h(t.metrics.row_height)
        .px(12.0)
        .gap(12.0)
        .center_y()
        .radius(t.radius.md)
        .focus_ring(t.border_metrics.focus_width, 1.0, t.border.focus)
        .child(icon(item.icon, t.metrics.icon_size).color(fg).a11y_hidden())
        .child(
            text(item.label)
                .font(body_style(t))
                .color(fg)
                .grow(1.0)
                .a11y_hidden(),
        );
    if let Some(count) = item.count {
        visual = visual.child(
            text(count)
                .font(caption_style(t))
                .color(t.fg.secondary)
                .a11y_hidden(),
        );
    }
    visual = if selected {
        // Neutral sidebar selection fill (never blue, recomputed in backdrop).
        visual.fill(t.surface.selected)
    } else {
        k.interactive_with(visual, t.custom.hover, t.surface.control_active)
    };
    let id = item.id;
    headless::Toggle::new(selected, visual)
        .label(item.label)
        .on_toggle(move |s: &mut AppState| s.selected_nav = id)
        .build()
}

fn article(s: &AppState, t: &AdwaitaTokens, k: &Kit, card_kit: &Kit, overlays: &mut Vec<El>) -> El {
    let title_str = if s.recording_title.text.trim().is_empty() {
        "Untitled recording".to_owned()
    } else {
        s.recording_title.text.clone()
    };

    let fav_icon = if s.favorite {
        &icons::STAR_FILLED
    } else {
        &icons::STAR
    };

    let header_controls = row()
        .w_full()
        .h(t.metrics.header_height)
        .px(7.0)
        .gap(t.metrics.gap)
        .center_y()
        .child(
            header_icon_button(&icons::PANE, "Toggle sidebar", t)
                .on_press(|s: &mut AppState| s.sidebar_collapsed = !s.sidebar_collapsed)
                .build(k)
                .key("ctx-collapse"),
        )
        .child(spacer())
        .child(
            header_icon_button(fav_icon, "Favorite", t)
                .pressed(s.favorite)
                .on_press(|s: &mut AppState| s.favorite = !s.favorite)
                .build(k)
                .key("ctx-favorite"),
        )
        .child(
            header_icon_button(&icons::DOTS, "More options", t)
                .on_press(|s: &mut AppState| s.status_message = "Options menu".into())
                .build(k)
                .key("ctx-more"),
        )
        .child(
            row().px(5.0).child(
                header_close_button(&icons::CLOSE, t)
                    .on_press(|s: &mut AppState| s.status_message = "Close requested".into())
                    .build(k)
                    .key("ctx-close"),
            ),
        );

    // Centered headerbar title overlaid behind controls so it sits strictly on the horizontal center.
    let centered_title = row()
        .w_full()
        .h(t.metrics.header_height)
        .absolute(0.0, 0.0)
        .center()
        .child(
            text(title_str)
                .font(body_bold_style(t))
                .color(t.header_fg()),
        );

    let headerbar = el()
        .key("content-headerbar")
        .w_full()
        .h(t.metrics.header_height)
        .fill(t.custom.header)
        .child(centered_title)
        .child(header_controls);

    let player = player_row(s, t, k);
    let tabs = segmented_group(
        "ctx-tabs",
        "Inspector tabs",
        &[
            SegmentSpec {
                label: "Details",
                icon: None,
            },
            SegmentSpec {
                label: "Audio",
                icon: None,
            },
            SegmentSpec {
                label: "Notes",
                icon: None,
            },
        ],
        s.inspector_tab,
        Some(94.0),
        true,
        t,
        k,
        |s: &mut AppState, i, _| s.inspector_tab = i,
    );

    let panel = match s.inspector_tab {
        0 => details_card(s, t, card_kit, overlays),
        1 => audio_card(t),
        _ => notes_area(s, k),
    };

    let inspector = col()
        .key("ctx-inspector")
        .w_full()
        .grow(1.0)
        .px(56.0)
        .py(24.0)
        .items_center()
        .child(
            col()
                .w_full()
                .max_w(640.0)
                .items_center()
                .child(player)
                .child(row().mt(20.0).mb(16.0).child(tabs))
                .child(panel),
        );

    let footer = row()
        .key("ctx-footer")
        .w_full()
        .px(14.0)
        .py(8.0)
        .gap(12.0)
        .center_y()
        .child(icon(&icons::CHECK, t.metrics.icon_size).color(t.custom.accent_text))
        .child(
            text(s.status_message.clone())
                .font(caption_style(t))
                .color(t.fg.secondary)
                .grow(1.0),
        )
        .child(
            text("48 kHz · Stereo · 32.4 MB")
                .font(caption_style(t))
                .color(t.fg.secondary),
        );

    col()
        .key("ctx-article")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .child(headerbar)
        .child(
            el().w_full()
                .h(t.border_metrics.width)
                .fill(t.border.default),
        )
        .child(inspector)
        .child(
            el().w_full()
                .h(t.border_metrics.width)
                .fill(t.border.default),
        )
        .child(footer)
}

fn player_row(s: &AppState, t: &AdwaitaTokens, k: &Kit) -> El {
    let play_glyph = if s.playing {
        &icons::PAUSE
    } else {
        &icons::PLAY
    };
    let play_label = if s.playing { "Pause" } else { "Play" };
    let play_visual = k.interactive_with(
        row()
            .key("ctx-play")
            .size(44.0, 44.0)
            .center()
            .radius(t.radius.round)
            .fill(t.accent.fill)
            .focus_ring(t.border_metrics.focus_width, 1.0, t.border.focus)
            .child(
                icon(play_glyph, t.metrics.icon_size)
                    .color(t.fg.on_accent)
                    .a11y_hidden(),
            ),
        t.accent.hover,
        t.accent.active,
    );
    let play_btn = headless::Button::new(play_visual)
        .label(play_label)
        .on_press(|s: &mut AppState| s.playing = !s.playing)
        .build();

    let bar_count = 88usize;
    let played_bars = 36usize;
    let mut wave = row()
        .key("ctx-waveform")
        .grow(1.0)
        .h(54.0)
        .gap(2.0)
        .center_y()
        .a11y_hidden();
    for n in 0..bar_count {
        let nf = n as f32;
        let pct = 8.0
            + ((nf * 11.2).sin() * (nf * 0.17).cos() * 61.0).abs()
            + (nf * 0.7).sin().powi(2) * 26.0;
        let h = (54.0 * (pct / 100.0)).clamp(4.0, 52.0);
        let fill: Color = if n < played_bars {
            t.accent.fill
        } else {
            t.custom.wave
        };
        wave = wave.child(
            el().grow(1.0)
                .min_w(1.5)
                .h(h)
                .radius(t.radius.round)
                .fill(fill),
        );
    }

    let timecode = text(if s.playing {
        "01:24 / 03:12"
    } else {
        "01:18 / 03:12"
    })
    .font(mono_style(t))
    .color(t.fg.secondary);

    row()
        .w_full()
        .gap(t.metrics.panel_padding)
        .center_y()
        .child(play_btn)
        .child(wave)
        .child(timecode)
}

fn details_card(s: &AppState, t: &AdwaitaTokens, k: &Kit, overlays: &mut Vec<El>) -> El {
    let title_input = row().w(316.0).child(
        TextInput::new(&s.recording_title)
            .label("Title")
            .width(None)
            .on_edit(|s: &mut AppState| &mut s.recording_title)
            .build(k)
            .key("ctx-title-input"),
    );

    let collection_select = row().w(316.0).child(adwaita_select(
        "ctx-collection",
        "Collection",
        COLLECTIONS,
        &s.collection,
        &s.collection_select,
        |s: &mut AppState| &mut s.collection_select,
        |s: &mut AppState, val, _| s.collection = val.to_owned(),
        k,
        overlays,
    ));

    let keep_offline = Switch::new(s.keep_offline)
        .label("Keep offline")
        .hide_label()
        .on_toggle(|s: &mut AppState| s.keep_offline = !s.keep_offline)
        .build(k)
        .key("ctx-keep-offline");

    grouped_card(
        vec![
            card_row("Title", title_input, t),
            card_row("Collection", collection_select, t),
            card_row("Keep offline", keep_offline, t),
        ],
        t,
    )
}

fn audio_card(t: &AdwaitaTokens) -> El {
    let val = |v: &'static str| text(v).font(body_bold_style(t)).color(t.fg.primary);
    grouped_card(
        vec![
            card_row("Format", val("FLAC"), t),
            card_row("Sample rate", val("48 kHz"), t),
            card_row("Channels", val("Stereo"), t),
        ],
        t,
    )
}

fn notes_area(s: &AppState, k: &Kit) -> El {
    TextArea::new(&s.context_notes)
        .label("Notes")
        .width(None)
        .rows(6)
        .on_edit(|s: &mut AppState| &mut s.context_notes)
        .build(k)
        .h(164.0)
        .key("ctx-notes")
}

use rune_kit_core::{ButtonSkin, ButtonVariant, Kit, ScrollBarStyle};
use runestone::theme::{Chrome, Theme};

pub fn theme() -> Theme {
    Theme::new(
        ("sans-serif", "monospace"),
        |env, _, _, _| {
            let mut kit = Kit::neutral(env.dark);
            kit.metrics.text_area = Some(rune_kit_core::TextAreaMetrics::kit(&kit));
            kit
        },
        |env, _| {
            let k = Kit::neutral(env.dark);
            Chrome {
                header: k.c.page,
                header_ink: k.c.std_text,
                navigation_selection: k.c.bg_accent,
                data_selection: k.c.bg_accent,
                header_height: 40.,
                row_height: 36.,
                sidebar_width: 180.,
                gap: 8.,
                panel_padding: 10.,
                scroll_bar: ScrollBarStyle::native(k.c.border_strong, k.c.text_muted),
                primary: ButtonSkin::for_variant(&k, ButtonVariant::Submit),
                destructive: ButtonSkin::for_variant(&k, ButtonVariant::Danger),
            }
        },
    )
}

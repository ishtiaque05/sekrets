//! Visual design tokens, Dark/Light palettes, and reusable `iced` styles for Sekrets.

use iced::widget::{button, container, text};
use iced::{Background, Border, Color, Theme};

pub const SPACE_XXS: f32 = 4.0;
pub const SPACE_XS: f32 = 6.0;
pub const SPACE_SM: f32 = 10.0;
pub const SPACE_MD: f32 = 16.0;
pub const SPACE_LG: f32 = 24.0;
pub const SPACE_XL: f32 = 36.0;

/// Width of single-column auth and action forms.
pub const FORM_WIDTH: f32 = 450.0;

/// Width of the master credential list sidebar in the split workspace.
pub const SIDEBAR_WIDTH: f32 = 330.0;

pub const TITLE_SIZE: u16 = 25;
pub const HEADING_SIZE: u16 = 18;
pub const SUBHEADING_SIZE: u16 = 16;
pub const BODY_SIZE: u16 = 14;
pub const CAPTION_SIZE: u16 = 13;
pub const MICRO_SIZE: u16 = 11;
pub const PASSWORD_SIZE: u16 = 19;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::Dark => ThemeMode::Light,
            ThemeMode::Light => ThemeMode::Dark,
        }
    }

    pub fn is_dark(self) -> bool {
        matches!(self, ThemeMode::Dark)
    }
}

/// Builds the `iced::Theme` for the given [`ThemeMode`].
pub fn theme_for(mode: ThemeMode) -> Theme {
    match mode {
        ThemeMode::Dark => Theme::custom(
            "Sekrets Dark".to_string(),
            iced::theme::Palette {
                background: Color::from_rgb8(0x14, 0x16, 0x1b),
                text: Color::from_rgb8(0xe7, 0xe8, 0xec),
                primary: Color::from_rgb8(0x4f, 0xd6, 0xc0),
                success: Color::from_rgb8(0x6e, 0xe7, 0xa0),
                danger: Color::from_rgb8(0xf2, 0x68, 0x5b),
            },
        ),
        ThemeMode::Light => Theme::custom(
            "Sekrets Light".to_string(),
            iced::theme::Palette {
                background: Color::from_rgb8(0xf6, 0xf8, 0xfb),
                text: Color::from_rgb8(0x17, 0x1c, 0x26),
                primary: Color::from_rgb8(0x0f, 0x8b, 0x79),
                success: Color::from_rgb8(0x16, 0x80, 0x4b),
                danger: Color::from_rgb8(0xc9, 0x3b, 0x31),
            },
        ),
    }
}

pub fn is_dark(theme: &Theme) -> bool {
    theme.palette().background.r < 0.5
}

pub fn primary_color(theme: &Theme) -> Color {
    theme.palette().primary
}

pub fn text_color(theme: &Theme) -> Color {
    theme.palette().text
}

pub fn primary_button_text(theme: &Theme) -> Color {
    theme.extended_palette().primary.strong.text
}

pub fn danger_button_text(theme: &Theme) -> Color {
    theme.extended_palette().danger.base.text
}

pub fn muted_color(theme: &Theme) -> Color {
    theme.palette().text.scale_alpha(0.62)
}

pub fn success_color(theme: &Theme) -> Color {
    theme.palette().success
}

pub fn danger_color(theme: &Theme) -> Color {
    theme.palette().danger
}

pub fn warning_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_rgb8(0xf5, 0xb0, 0x41)
    } else {
        Color::from_rgb8(0xb4, 0x53, 0x09)
    }
}

pub fn info_color(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_rgb8(0x60, 0xa5, 0xfa)
    } else {
        Color::from_rgb8(0x1d, 0x4e, 0xd8)
    }
}

/// Maps `zxcvbn` score (`0..=4`) to a semantic strength color.
pub fn strength_color(theme: &Theme, score: u8) -> Color {
    match score {
        0 => danger_color(theme),
        1 => {
            if is_dark(theme) {
                Color::from_rgb8(0xf5, 0x9e, 0x0b)
            } else {
                Color::from_rgb8(0xc2, 0x41, 0x0c)
            }
        }
        2 => warning_color(theme),
        3 => {
            if is_dark(theme) {
                Color::from_rgb8(0x2d, 0xd4, 0xbf)
            } else {
                Color::from_rgb8(0x0d, 0x94, 0x88)
            }
        }
        _ => success_color(theme),
    }
}

/// Maps overall vault health score (`0..=100`) to a semantic status color.
pub fn health_score_color(theme: &Theme, score: u8) -> Color {
    if score >= 80 {
        success_color(theme)
    } else if score >= 55 {
        warning_color(theme)
    } else {
        danger_color(theme)
    }
}

fn surface_elevated(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_rgb8(0x1b, 0x1e, 0x26)
    } else {
        Color::from_rgb8(0xff, 0xff, 0xff)
    }
}

fn surface_subtle_bg(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_rgb8(0x17, 0x1a, 0x21)
    } else {
        Color::from_rgb8(0xee, 0xf2, 0xf7)
    }
}

fn border_subtle(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_rgb8(0x28, 0x2d, 0x38)
    } else {
        Color::from_rgb8(0xd9, 0xe0, 0xea)
    }
}

fn border_strong(theme: &Theme) -> Color {
    if is_dark(theme) {
        Color::from_rgb8(0x35, 0x3c, 0x4b)
    } else {
        Color::from_rgb8(0xc2, 0xcc, 0xda)
    }
}

/// Top header bar across unlocked views.
pub fn header_bar(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface_elevated(theme))),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border_subtle(theme),
        },
        ..container::Style::default()
    }
}

/// Left master sidebar container.
pub fn sidebar(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface_subtle_bg(theme))),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border_subtle(theme),
        },
        ..container::Style::default()
    }
}

/// Elevated card used for auth flows, forms, and detail focus cards.
pub fn card(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface_elevated(theme))),
        border: Border {
            width: 1.0,
            radius: 12.0.into(),
            color: border_subtle(theme),
        },
        ..container::Style::default()
    }
}

/// Subtle nested surface card inside the detail workspace or empty state.
pub fn surface_panel(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface_subtle_bg(theme))),
        border: Border {
            width: 1.0,
            radius: 10.0.into(),
            color: border_subtle(theme),
        },
        ..container::Style::default()
    }
}

/// Monospace password readout box.
pub fn password_chip(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(theme.palette().background)),
        border: Border {
            width: 1.0,
            radius: 8.0.into(),
            color: border_strong(theme),
        },
        ..container::Style::default()
    }
}

/// Compact pill showing the active vault path on auth screens.
pub fn path_pill(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface_subtle_bg(theme))),
        border: Border {
            width: 1.0,
            radius: 6.0.into(),
            color: border_subtle(theme),
        },
        ..container::Style::default()
    }
}

/// Bottom status/toast & clipboard countdown strip.
pub fn toast_bar(theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(surface_elevated(theme))),
        border: Border {
            width: 1.0,
            radius: 0.0.into(),
            color: border_subtle(theme),
        },
        ..container::Style::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    Info,
    Warning,
    Danger,
}

impl BannerKind {
    pub fn accent(self, theme: &Theme) -> Color {
        match self {
            BannerKind::Info => info_color(theme),
            BannerKind::Warning => warning_color(theme),
            BannerKind::Danger => danger_color(theme),
        }
    }
}

pub fn banner(kind: BannerKind) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let accent = kind.accent(theme);
        container::Style {
            background: Some(Background::Color(accent.scale_alpha(0.10))),
            border: Border {
                width: 1.0,
                radius: 8.0.into(),
                color: accent.scale_alpha(0.35),
            },
            ..container::Style::default()
        }
    }
}

pub fn pill_badge(color_fn: fn(&Theme) -> Color) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let color = color_fn(theme);
        container::Style {
            background: Some(Background::Color(color.scale_alpha(0.14))),
            text_color: Some(color),
            border: Border {
                width: 1.0,
                radius: 999.0.into(),
                color: color.scale_alpha(0.32),
            },
            ..container::Style::default()
        }
    }
}

pub fn strength_segment(active: bool, score: u8) -> impl Fn(&Theme) -> container::Style {
    move |theme| {
        let color = if active {
            strength_color(theme, score)
        } else {
            border_subtle(theme)
        };
        container::Style {
            background: Some(Background::Color(color)),
            border: Border {
                width: 0.0,
                radius: 3.0.into(),
                color: Color::TRANSPARENT,
            },
            ..container::Style::default()
        }
    }
}

pub fn dot_indicator(score: u8) -> impl Fn(&Theme) -> container::Style {
    move |theme| container::Style {
        background: Some(Background::Color(strength_color(theme, score))),
        border: Border {
            width: 0.0,
            radius: 999.0.into(),
            color: Color::TRANSPARENT,
        },
        ..container::Style::default()
    }
}

fn list_row_style(theme: &Theme, status: button::Status, selected: bool) -> button::Style {
    let primary = primary_color(theme);
    let background = if selected {
        match status {
            button::Status::Hovered | button::Status::Pressed => primary.scale_alpha(0.20),
            _ => primary.scale_alpha(0.14),
        }
    } else {
        match status {
            button::Status::Hovered | button::Status::Pressed => {
                text_color(theme).scale_alpha(0.06)
            }
            _ => Color::TRANSPARENT,
        }
    };

    let border = if selected {
        Border {
            width: 1.0,
            radius: 8.0.into(),
            color: primary.scale_alpha(0.45),
        }
    } else {
        Border {
            width: 0.0,
            radius: 8.0.into(),
            color: Color::TRANSPARENT,
        }
    };

    button::Style {
        background: Some(Background::Color(background)),
        text_color: text_color(theme),
        border,
        ..button::Style::default()
    }
}

/// Unselected sidebar credential row.
pub fn list_row(theme: &Theme, status: button::Status) -> button::Style {
    list_row_style(theme, status, false)
}

/// Selected sidebar credential row.
pub fn list_row_selected(theme: &Theme, status: button::Status) -> button::Style {
    list_row_style(theme, status, true)
}

/// Interactive ghost button with hover background highlight.
pub fn ghost_button(theme: &Theme, status: button::Status) -> button::Style {
    let base_text = text_color(theme);
    let (bg, fg) = match status {
        button::Status::Hovered => (
            Some(Background::Color(base_text.scale_alpha(0.08))),
            base_text,
        ),
        button::Status::Pressed => (
            Some(Background::Color(base_text.scale_alpha(0.14))),
            base_text,
        ),
        button::Status::Disabled => (None, base_text.scale_alpha(0.35)),
        button::Status::Active => (None, base_text.scale_alpha(0.82)),
    };
    button::Style {
        background: bg,
        text_color: fg,
        border: Border {
            width: 0.0,
            radius: 6.0.into(),
            color: Color::TRANSPARENT,
        },
        ..button::Style::default()
    }
}

/// Subtle bordered secondary button.
pub fn secondary_button(theme: &Theme, status: button::Status) -> button::Style {
    let base_text = text_color(theme);
    let bg = match status {
        button::Status::Hovered => surface_subtle_bg(theme),
        button::Status::Pressed => border_subtle(theme),
        button::Status::Disabled => surface_subtle_bg(theme).scale_alpha(0.5),
        button::Status::Active => surface_elevated(theme),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: if matches!(status, button::Status::Disabled) {
            base_text.scale_alpha(0.4)
        } else {
            base_text
        },
        border: Border {
            width: 1.0,
            radius: 7.0.into(),
            color: border_strong(theme),
        },
        ..button::Style::default()
    }
}

/// Compact inline icon button (eye toggle, copy, clear).
pub fn icon_button(theme: &Theme, status: button::Status) -> button::Style {
    let base_text = text_color(theme);
    let bg = match status {
        button::Status::Hovered => Some(Background::Color(base_text.scale_alpha(0.09))),
        button::Status::Pressed => Some(Background::Color(base_text.scale_alpha(0.16))),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: base_text.scale_alpha(0.85),
        border: Border {
            width: 0.0,
            radius: 6.0.into(),
            color: Color::TRANSPARENT,
        },
        ..button::Style::default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterAccent {
    Neutral,
    Danger,
    Warning,
    Info,
}

impl FilterAccent {
    fn color(self, theme: &Theme) -> Color {
        match self {
            FilterAccent::Neutral => primary_color(theme),
            FilterAccent::Danger => danger_color(theme),
            FilterAccent::Warning => warning_color(theme),
            FilterAccent::Info => info_color(theme),
        }
    }
}

/// Clickable health filter chip (`All`, `Weak`, `Reused`, `Stale`).
pub fn filter_chip(
    active: bool,
    accent: FilterAccent,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme, status| {
        let accent_color = accent.color(theme);
        let (bg, border_color, txt) = if active {
            let alpha = match status {
                button::Status::Hovered | button::Status::Pressed => 0.24,
                _ => 0.16,
            };
            (
                accent_color.scale_alpha(alpha),
                accent_color.scale_alpha(0.55),
                accent_color,
            )
        } else {
            let bg = match status {
                button::Status::Hovered | button::Status::Pressed => {
                    text_color(theme).scale_alpha(0.07)
                }
                _ => surface_elevated(theme),
            };
            (bg, border_subtle(theme), muted_color(theme))
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: txt,
            border: Border {
                width: 1.0,
                radius: 999.0.into(),
                color: border_color,
            },
            ..button::Style::default()
        }
    }
}

pub fn muted_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(muted_color(theme)),
    }
}

pub fn danger_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(danger_color(theme)),
    }
}

pub fn warning_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(warning_color(theme)),
    }
}

pub fn primary_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(primary_color(theme)),
    }
}

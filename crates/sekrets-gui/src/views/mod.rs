//! Shared UI primitives and modular view builders for Sekrets.

pub mod auth;
pub mod forms;
pub mod import;
pub mod versions;
pub mod workspace;

use iced::widget::{button, column, container, row, scrollable, text, text_input, Space};
use iced::{Alignment, Color, Element, Font, Length, Theme};
use sekrets_core::analyze_password;

use crate::icons;
use crate::screen::Message;
use crate::style::{self, ThemeMode};

pub fn locked_password_id() -> text_input::Id {
    text_input::Id::new("locked_password")
}

pub fn create_password_id() -> text_input::Id {
    text_input::Id::new("create_password")
}

pub fn create_confirm_id() -> text_input::Id {
    text_input::Id::new("create_confirm")
}

pub fn search_input_id() -> text_input::Id {
    text_input::Id::new("search_credentials")
}

pub fn edit_account_id() -> text_input::Id {
    text_input::Id::new("edit_account")
}

pub fn change_mp_new_id() -> text_input::Id {
    text_input::Id::new("change_mp_new")
}

pub fn version_password_id() -> text_input::Id {
    text_input::Id::new("version_password")
}

pub fn import_password_id() -> text_input::Id {
    text_input::Id::new("import_password")
}

pub fn centered_message<'a>(message: &'a str) -> Element<'a, Message> {
    container(
        text(message)
            .size(style::BODY_SIZE)
            .style(style::muted_text),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .into()
}

pub fn card_screen<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    let card = container(content.into())
        .width(Length::Fixed(style::FORM_WIDTH))
        .padding(style::SPACE_XL)
        .style(style::card);
    container(scrollable(
        container(card)
            .width(Length::Fill)
            .padding([style::SPACE_LG, style::SPACE_MD])
            .center_x(Length::Fill),
    ))
    .width(Length::Fill)
    .height(Length::Fill)
    .center_y(Length::Fill)
    .into()
}

pub fn subview_header<'a>(
    title: &'a str,
    back_message: Option<Message>,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let mut back_btn = button(
        row![
            icons::icon(icons::ARROW_LEFT_SVG, 15.0, style::text_color),
            text("Back").size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XS)
        .align_y(Alignment::Center),
    )
    .padding([style::SPACE_XS, style::SPACE_SM])
    .style(style::ghost_button);
    if let Some(msg) = back_message {
        back_btn = back_btn.on_press(msg);
    }

    let lock_btn = button(
        row![
            icons::icon(icons::LOCK_SVG, 14.0, style::text_color),
            text("Lock").size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XS)
        .align_y(Alignment::Center),
    )
    .on_press(Message::LockNow)
    .padding([style::SPACE_XS, style::SPACE_SM])
    .style(style::secondary_button);

    let bar = row![
        back_btn,
        text(title).size(style::HEADING_SIZE),
        Space::with_width(Length::Fill),
        theme_toggle_button(theme_mode),
        lock_btn,
    ]
    .spacing(style::SPACE_SM)
    .align_y(Alignment::Center);

    container(bar)
        .padding([style::SPACE_SM, style::SPACE_LG])
        .width(Length::Fill)
        .style(style::header_bar)
        .into()
}

pub fn theme_toggle_button<'a>(theme_mode: ThemeMode) -> Element<'a, Message> {
    let (svg_bytes, label) = if theme_mode.is_dark() {
        (icons::SUN_SVG, "Light")
    } else {
        (icons::MOON_SVG, "Dark")
    };
    button(
        row![
            icons::icon(svg_bytes, 15.0, style::muted_color),
            text(label).size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XXS)
        .align_y(Alignment::Center),
    )
    .on_press(Message::ToggleTheme)
    .padding([style::SPACE_XS, style::SPACE_SM])
    .style(style::ghost_button)
    .into()
}

pub fn ghost<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a, Message> {
    let mut btn = button(text(label).size(style::CAPTION_SIZE))
        .padding([style::SPACE_XS, style::SPACE_SM])
        .style(style::ghost_button);
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

pub fn primary_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a, Message> {
    let mut btn = button(text(label).width(Length::Fill).center())
        .padding(style::SPACE_SM)
        .width(Length::Fill)
        .style(button::primary);
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

pub fn secondary_button<'a>(label: &'a str, on_press: Option<Message>) -> Element<'a, Message> {
    let mut btn = button(text(label).width(Length::Fill).center())
        .padding(style::SPACE_SM)
        .width(Length::Fill)
        .style(style::secondary_button);
    if let Some(msg) = on_press {
        btn = btn.on_press(msg);
    }
    btn.into()
}

#[allow(clippy::too_many_arguments)]
pub fn password_input_with_toggle<'a>(
    placeholder: &'a str,
    value: &'a str,
    shown: bool,
    id: Option<text_input::Id>,
    disabled: bool,
    monospace: bool,
    on_input: impl Fn(String) -> Message + 'a,
    on_submit: Option<Message>,
    on_toggle: Message,
) -> Element<'a, Message> {
    let mut input = text_input(placeholder, value)
        .padding(style::SPACE_SM)
        .width(Length::Fill)
        .secure(!shown);
    if let Some(widget_id) = id {
        input = input.id(widget_id);
    }
    if monospace {
        input = input.font(Font::MONOSPACE);
    }
    if !disabled {
        input = input.on_input(on_input);
        if let Some(submit_msg) = on_submit {
            input = input.on_submit(submit_msg);
        }
    }

    let toggle_icon = if shown {
        icons::EYE_OFF_SVG
    } else {
        icons::EYE_SVG
    };
    let mut eye_btn = button(icons::icon(toggle_icon, 17.0, style::muted_color))
        .padding([style::SPACE_XS, style::SPACE_SM])
        .style(style::icon_button);
    if !disabled {
        eye_btn = eye_btn.on_press(on_toggle);
    }

    row![input, eye_btn]
        .spacing(style::SPACE_XS)
        .align_y(Alignment::Center)
        .into()
}

pub fn strength_bar_and_feedback<'a>(
    password: &str,
    user_inputs: &[&str],
    show_feedback: bool,
) -> Element<'a, Message> {
    let analysis = analyze_password(password, user_inputs);
    let score = analysis.score;
    let lit_segments = if password.is_empty() {
        0
    } else {
        (usize::from(score) + 1).min(5)
    };

    let mut segments = row![].spacing(style::SPACE_XXS);
    for idx in 0..5 {
        segments = segments.push(
            container(Space::new(Length::Fill, 6.0))
                .width(Length::Fill)
                .style(style::strength_segment(idx < lit_segments, score)),
        );
    }

    let label_text = if password.is_empty() {
        "No password entered".to_string()
    } else {
        analysis.label.to_string()
    };

    let meta_row = row![
        text(label_text)
            .size(style::CAPTION_SIZE)
            .style(move |theme| text::Style {
                color: Some(if lit_segments == 0 {
                    style::muted_color(theme)
                } else {
                    style::strength_color(theme, score)
                }),
            }),
        Space::with_width(Length::Fill),
        text(if password.is_empty() {
            String::new()
        } else {
            format!("Crack time: {}", analysis.crack_time_display)
        })
        .size(style::CAPTION_SIZE)
        .style(style::muted_text),
    ]
    .align_y(Alignment::Center);

    let mut col = column![segments, meta_row].spacing(style::SPACE_XS);

    if show_feedback && !password.is_empty() && score <= 2 {
        if let Some(warning) = analysis.warning {
            col = col.push(
                text(warning)
                    .size(style::CAPTION_SIZE)
                    .style(style::warning_text),
            );
        }
        if let Some(suggestion) = analysis.suggestions.first() {
            col = col.push(
                text(suggestion.clone())
                    .size(style::CAPTION_SIZE)
                    .style(style::muted_text),
            );
        }
    }

    col.into()
}

pub fn pill_badge<'a>(
    svg_bytes: Option<&'static [u8]>,
    label: String,
    color_fn: fn(&Theme) -> Color,
) -> Element<'a, Message> {
    let mut inner = row![].spacing(style::SPACE_XXS).align_y(Alignment::Center);
    if let Some(bytes) = svg_bytes {
        inner = inner.push(icons::icon(bytes, 13.0, color_fn));
    }
    inner = inner.push(text(label).size(style::MICRO_SIZE));
    container(inner)
        .padding([3.0, 9.0])
        .style(style::pill_badge(color_fn))
        .into()
}

pub fn status_bar<'a>(
    toast: Option<&'a str>,
    clipboard_remaining_secs: Option<u64>,
) -> Option<Element<'a, Message>> {
    if toast.is_none() && clipboard_remaining_secs.is_none() {
        return None;
    }

    let mut bar = row![].spacing(style::SPACE_SM).align_y(Alignment::Center);
    if let Some(msg) = toast {
        bar = bar
            .push(icons::icon(icons::CHECK_SVG, 14.0, style::primary_color))
            .push(text(msg).size(style::CAPTION_SIZE));
    }
    bar = bar.push(Space::with_width(Length::Fill));

    if let Some(secs) = clipboard_remaining_secs {
        bar = bar
            .push(
                text(format!("Clipboard clears in {}s", secs))
                    .size(style::CAPTION_SIZE)
                    .style(style::warning_text),
            )
            .push(
                button(text("Clear now").size(style::MICRO_SIZE))
                    .on_press(Message::ClearClipboardNow)
                    .padding([3.0, 8.0])
                    .style(style::secondary_button),
            );
    }

    Some(
        container(bar)
            .padding([style::SPACE_XS, style::SPACE_LG])
            .width(Length::Fill)
            .style(style::toast_bar)
            .into(),
    )
}

//! Add/Edit credential (with configurable password generator), Delete confirmation,
//! and Change Master Password views.

use iced::widget::{button, checkbox, column, container, row, slider, text, text_input, Space};
use iced::{Alignment, Element, Length};
use sekrets_core::{GeneratorOptions, VaultError};

use crate::icons;
use crate::screen::Message;
use crate::style::{self, BannerKind, ThemeMode};
use crate::views::{
    card_screen, change_mp_new_id, edit_account_id, ghost, password_input_with_toggle,
    primary_button, strength_bar_and_feedback, subview_header,
};

#[allow(clippy::too_many_arguments)]
pub fn view_edit<'a>(
    key: Option<&(String, String)>,
    account: &'a str,
    username: &'a str,
    password: &'a str,
    show_password: bool,
    generator: GeneratorOptions,
    error: Option<&'a VaultError>,
    busy: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let title = if key.is_some() {
        "Edit credential"
    } else {
        "Add credential"
    };

    let mut account_input = text_input("Account (e.g. GitHub)", account)
        .id(edit_account_id())
        .padding(style::SPACE_SM);
    let mut username_input = text_input("Username or email", username).padding(style::SPACE_SM);
    if !busy {
        account_input = account_input.on_input(Message::EditAccountChanged);
        username_input = username_input.on_input(Message::EditUsernameChanged);
    }

    let length_u16 = (generator.length.clamp(12, 64)) as u16;
    let mut length_slider = slider(12u16..=64u16, length_u16, |v| {
        Message::GeneratorLengthChanged(v as usize)
    })
    .default(20u16);
    if busy {
        // Keep slider non-interactive by mapping to a harmless current length when busy
        length_slider = slider(12u16..=64u16, length_u16, move |_| {
            Message::GeneratorLengthChanged(length_u16 as usize)
        });
    }

    let mut cb_upper = checkbox("A-Z", generator.upper).size(16);
    let mut cb_lower = checkbox("a-z", generator.lower).size(16);
    let mut cb_digits = checkbox("0-9", generator.digits).size(16);
    let mut cb_symbols = checkbox("!@#", generator.symbols).size(16);
    if !busy {
        cb_upper = cb_upper.on_toggle(Message::GeneratorUpperToggled);
        cb_lower = cb_lower.on_toggle(Message::GeneratorLowerToggled);
        cb_digits = cb_digits.on_toggle(Message::GeneratorDigitsToggled);
        cb_symbols = cb_symbols.on_toggle(Message::GeneratorSymbolsToggled);
    }

    let mut gen_btn = button(
        row![
            icons::icon(icons::SPARKLE_SVG, 14.0, style::text_color),
            text("Generate").size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XXS)
        .align_y(Alignment::Center),
    )
    .padding([style::SPACE_XS, style::SPACE_SM])
    .style(style::secondary_button);
    if !busy {
        gen_btn = gen_btn.on_press(Message::GeneratePassword);
    }

    let generator_panel = container(
        column![
            row![
                text("Password generator").size(style::CAPTION_SIZE),
                Space::with_width(Length::Fill),
                text(format!("Length: {}", length_u16))
                    .size(style::CAPTION_SIZE)
                    .style(style::muted_text),
            ]
            .align_y(Alignment::Center),
            length_slider,
            row![
                cb_upper,
                cb_lower,
                cb_digits,
                cb_symbols,
                Space::with_width(Length::Fill),
                gen_btn,
            ]
            .spacing(style::SPACE_SM)
            .align_y(Alignment::Center),
        ]
        .spacing(style::SPACE_XS),
    )
    .padding(style::SPACE_SM)
    .width(Length::Fill)
    .style(style::surface_panel);

    let mut col = column![
        text(title).size(style::TITLE_SIZE),
        account_input,
        username_input,
        password_input_with_toggle(
            "Password",
            password,
            show_password,
            None,
            busy,
            true,
            Message::EditPasswordChanged,
            Some(Message::EditSubmitted),
            Message::ToggleEditShowPassword,
        ),
        generator_panel,
        strength_bar_and_feedback(password, &[account, username], true),
    ]
    .spacing(style::SPACE_MD);

    if let Some(err) = error {
        col = col.push(
            container(
                text(err.to_string())
                    .size(style::CAPTION_SIZE)
                    .style(style::danger_text),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::banner(BannerKind::Danger)),
        );
    }

    col = col.push(
        row![
            primary_button(
                if busy { "Saving…" } else { "Save" },
                (!busy).then_some(Message::EditSubmitted),
            ),
            ghost("Cancel", (!busy).then_some(Message::NavigateToBrowse)),
        ]
        .spacing(style::SPACE_MD)
        .align_y(Alignment::Center),
    );

    column![
        subview_header(
            title,
            (!busy).then_some(Message::NavigateToBrowse),
            theme_mode
        ),
        card_screen(col),
    ]
    .height(Length::Fill)
    .into()
}

pub fn view_delete_confirm<'a>(
    key: &(String, String),
    error: Option<&'a VaultError>,
    busy: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let mut col = column![
        text("Delete credential?").size(style::TITLE_SIZE),
        text(format!(
            "This permanently removes {} ({}) from your vault. This cannot be undone.",
            key.0, key.1
        ))
        .size(style::BODY_SIZE)
        .style(style::muted_text),
    ]
    .spacing(style::SPACE_MD);

    if let Some(err) = error {
        col = col.push(
            container(
                text(err.to_string())
                    .size(style::CAPTION_SIZE)
                    .style(style::danger_text),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::banner(BannerKind::Danger)),
        );
    }

    let mut delete_btn = button(
        row![
            icons::icon(icons::TRASH_SVG, 15.0, style::danger_button_text),
            text(if busy { "Deleting…" } else { "Delete" }),
        ]
        .spacing(style::SPACE_XS)
        .align_y(Alignment::Center),
    )
    .padding(style::SPACE_SM)
    .width(Length::Fill)
    .style(button::danger);
    if !busy {
        delete_btn = delete_btn.on_press(Message::DeleteConfirmed);
    }

    col = col.push(
        row![
            delete_btn,
            ghost("Cancel", (!busy).then_some(Message::DeleteCancelled)),
        ]
        .spacing(style::SPACE_MD)
        .align_y(Alignment::Center),
    );

    column![
        subview_header(
            "Delete credential",
            (!busy).then_some(Message::DeleteCancelled),
            theme_mode,
        ),
        card_screen(col),
    ]
    .height(Length::Fill)
    .into()
}

#[allow(clippy::too_many_arguments)]
pub fn view_change_master_password<'a>(
    new: &'a str,
    confirm: &'a str,
    show_new: bool,
    show_confirm: bool,
    error: Option<&'a VaultError>,
    busy: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let mut col = column![
        text("Change master password").size(style::TITLE_SIZE),
        text(
            "A backup snapshot of your vault is saved in Versions automatically before re-encrypting.",
        )
        .size(style::CAPTION_SIZE)
        .style(style::muted_text),
        password_input_with_toggle(
            "New master password",
            new,
            show_new,
            Some(change_mp_new_id()),
            busy,
            false,
            Message::ChangeMpNewChanged,
            None,
            Message::ToggleChangeMpShowNew,
        ),
        strength_bar_and_feedback(new, &[], true),
        password_input_with_toggle(
            "Confirm new master password",
            confirm,
            show_confirm,
            None,
            busy,
            false,
            Message::ChangeMpConfirmChanged,
            Some(Message::ChangeMpSubmitted),
            Message::ToggleChangeMpShowConfirm,
        ),
    ]
    .spacing(style::SPACE_MD);

    if let Some(err) = error {
        col = col.push(
            container(
                text(err.to_string())
                    .size(style::CAPTION_SIZE)
                    .style(style::danger_text),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::banner(BannerKind::Danger)),
        );
    }

    col = col.push(
        row![
            primary_button(
                if busy {
                    "Updating…"
                } else {
                    "Change password"
                },
                (!busy).then_some(Message::ChangeMpSubmitted),
            ),
            ghost("Cancel", (!busy).then_some(Message::NavigateToBrowse)),
        ]
        .spacing(style::SPACE_MD)
        .align_y(Alignment::Center),
    );

    column![
        subview_header(
            "Change master password",
            (!busy).then_some(Message::NavigateToBrowse),
            theme_mode,
        ),
        card_screen(col),
    ]
    .height(Length::Fill)
    .into()
}

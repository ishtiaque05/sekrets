//! Authentication, vault creation, and format migration prompt views.

use std::path::Path;

use iced::widget::{column, container, horizontal_rule, row, text, Space};
use iced::{Alignment, Element, Font, Length};
use sekrets_core::VaultError;

use crate::icons;
use crate::screen::Message;
use crate::style::{self, BannerKind, ThemeMode};
use crate::views::{
    card_screen, create_confirm_id, create_password_id, ghost, locked_password_id,
    password_input_with_toggle, primary_button, secondary_button, strength_bar_and_feedback,
    theme_toggle_button,
};

fn auth_brand_header<'a>(
    title: &'a str,
    path: &Path,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let top_row = row![
        icons::brand_emblem(40.0),
        column![
            text(title).size(style::TITLE_SIZE),
            text("Quantum-hardened local vault")
                .size(style::CAPTION_SIZE)
                .style(style::muted_text),
        ]
        .spacing(2),
        Space::with_width(Length::Fill),
        theme_toggle_button(theme_mode),
    ]
    .spacing(style::SPACE_SM)
    .align_y(Alignment::Center);

    let path_pill = container(
        text(path.display().to_string())
            .font(Font::MONOSPACE)
            .size(style::MICRO_SIZE)
            .style(style::muted_text),
    )
    .padding([4.0, 8.0])
    .width(Length::Fill)
    .style(style::path_pill);

    column![top_row, path_pill].spacing(style::SPACE_SM).into()
}

#[allow(clippy::too_many_arguments)]
pub fn view_no_vault_found<'a>(
    path: &Path,
    password: &'a str,
    confirm: &'a str,
    show_password: bool,
    show_confirm: bool,
    error: Option<&'a str>,
    creating: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let mut col = column![
        auth_brand_header("Create your vault", path, theme_mode),
        text("Choose a strong master password to encrypt your new vault.")
            .size(style::BODY_SIZE)
            .style(style::muted_text),
        password_input_with_toggle(
            "Master password",
            password,
            show_password,
            Some(create_password_id()),
            creating,
            false,
            Message::CreatePasswordChanged,
            Some(Message::CreateFocusConfirm),
            Message::ToggleCreateShowPassword,
        ),
        strength_bar_and_feedback(password, &[], true),
        password_input_with_toggle(
            "Confirm master password",
            confirm,
            show_confirm,
            Some(create_confirm_id()),
            creating,
            false,
            Message::CreateConfirmChanged,
            Some(Message::CreateSubmitted),
            Message::ToggleCreateShowConfirm,
        ),
    ]
    .spacing(style::SPACE_MD);

    if let Some(err) = error {
        col = col.push(
            container(
                text(err)
                    .size(style::CAPTION_SIZE)
                    .style(style::danger_text),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::banner(BannerKind::Danger)),
        );
    }

    col = col
        .push(primary_button(
            if creating {
                "Creating…"
            } else {
                "Create vault"
            },
            (!creating).then_some(Message::CreateSubmitted),
        ))
        .push(horizontal_rule(1))
        .push(secondary_button(
            "Import existing .enc file",
            (!creating).then_some(Message::NavigateToImportBeforeUnlock),
        ));

    card_screen(col)
}

#[allow(clippy::too_many_arguments)]
pub fn view_locked<'a>(
    path: &Path,
    password: &'a str,
    show_password: bool,
    error: Option<&'a VaultError>,
    notice: Option<&'a str>,
    unlocking: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let mut col =
        column![auth_brand_header("Unlock your vault", path, theme_mode)].spacing(style::SPACE_MD);

    if let Some(msg) = notice {
        col = col.push(
            container(
                row![
                    icons::icon(icons::LOCK_SVG, 15.0, style::info_color),
                    text(msg).size(style::CAPTION_SIZE),
                ]
                .spacing(style::SPACE_XS)
                .align_y(Alignment::Center),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::banner(BannerKind::Info)),
        );
    }

    col = col.push(
        text("Enter your master password to decrypt your credentials.")
            .size(style::BODY_SIZE)
            .style(style::muted_text),
    );

    col = col.push(password_input_with_toggle(
        "Master password",
        password,
        show_password,
        Some(locked_password_id()),
        unlocking,
        false,
        Message::PasswordChanged,
        Some(Message::UnlockSubmitted),
        Message::ToggleLockShowPassword,
    ));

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

    col = col
        .push(primary_button(
            if unlocking { "Unlocking…" } else { "Unlock" },
            (!unlocking).then_some(Message::UnlockSubmitted),
        ))
        .push(horizontal_rule(1))
        .push(secondary_button(
            "Import existing .enc file",
            (!unlocking).then_some(Message::NavigateToImportBeforeUnlock),
        ));

    card_screen(col)
}

pub fn view_migration_prompt<'a>(path: &Path, theme_mode: ThemeMode) -> Element<'a, Message> {
    let col = column![
        auth_brand_header("Upgrade vault format", path, theme_mode),
        text("Your sekrets file uses an older format.")
            .size(style::HEADING_SIZE),
        text(
            "Upgrading converts your credentials to Quantum-Hardened v2 (Argon2id + AES-256-GCM + XChaCha20-Poly1305) with structured history. A backup snapshot is saved automatically in Versions first.",
        )
        .size(style::BODY_SIZE)
        .style(style::muted_text),
        row![
            primary_button("Upgrade now", Some(Message::MigrateAccepted)),
            ghost("Not now", Some(Message::MigrateDeclined)),
        ]
        .spacing(style::SPACE_MD)
        .align_y(Alignment::Center),
    ]
    .spacing(style::SPACE_MD);

    card_screen(col)
}

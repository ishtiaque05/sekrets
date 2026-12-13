//! `.enc` vault import views (both pre-unlock and unlocked merge/replace).

use iced::widget::{button, checkbox, column, container, radio, row, text, text_input};
use iced::{Alignment, Element, Font, Length};
use sekrets_core::ImportMode;

use crate::icons;
use crate::screen::Message;
use crate::style::{self, BannerKind, ThemeMode};
use crate::views::{
    card_screen, ghost, import_password_id, password_input_with_toggle, primary_button,
    subview_header, theme_toggle_button,
};

#[allow(clippy::too_many_arguments)]
fn import_file_and_password_fields<'a>(
    source_path: &'a str,
    password: &'a str,
    show_password: bool,
    hide_password_input: bool,
    busy: bool,
) -> Element<'a, Message> {
    let mut path_input = text_input("/path/to/sekrets.enc", source_path)
        .font(Font::MONOSPACE)
        .padding(style::SPACE_SM)
        .width(Length::Fill);
    if !busy {
        path_input = path_input.on_input(Message::ImportPathChanged);
    }

    let mut browse_btn = button(
        row![
            icons::icon(icons::UPLOAD_SVG, 14.0, style::text_color),
            text("Browse .enc file…").size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XXS)
        .align_y(Alignment::Center),
    )
    .padding([style::SPACE_SM, style::SPACE_SM])
    .style(style::secondary_button);
    if !busy {
        browse_btn = browse_btn.on_press(Message::ImportBrowseClicked);
    }

    let mut col = column![
        text("Source .enc file").size(style::CAPTION_SIZE),
        row![path_input, browse_btn]
            .spacing(style::SPACE_XS)
            .align_y(Alignment::Center),
    ]
    .spacing(style::SPACE_XS);

    if !hide_password_input {
        col = col
            .push(text("Password for the .enc file").size(style::CAPTION_SIZE))
            .push(password_input_with_toggle(
                "Import file master password",
                password,
                show_password,
                Some(import_password_id()),
                busy,
                false,
                Message::ImportPasswordChanged,
                Some(Message::ImportSubmitted),
                Message::ToggleImportShowPassword,
            ));
    }

    col.into()
}

#[allow(clippy::too_many_arguments)]
pub fn view_import_before_unlock<'a>(
    return_to_existing_vault: bool,
    source_path: &'a str,
    password: &'a str,
    show_password: bool,
    error: Option<&'a str>,
    importing: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let header_row = row![
        icons::brand_emblem(36.0),
        column![
            text("Import .enc vault").size(style::TITLE_SIZE),
            text("Supports Legacy v1 and Quantum-Hardened v2 files")
                .size(style::CAPTION_SIZE)
                .style(style::muted_text),
        ]
        .spacing(2)
        .width(Length::Fill),
        theme_toggle_button(theme_mode),
    ]
    .spacing(style::SPACE_SM)
    .align_y(Alignment::Center);

    let mut col = column![header_row].spacing(style::SPACE_MD);

    if return_to_existing_vault {
        col = col.push(
            container(
                text("A vault already exists on this device. Your current vault file will be backed up in Versions before importing.")
                    .size(style::CAPTION_SIZE)
                    .style(style::muted_text),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::banner(BannerKind::Info)),
        );
    }

    col = col.push(import_file_and_password_fields(
        source_path,
        password,
        show_password,
        false,
        importing,
    ));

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

    col = col.push(
        row![
            primary_button(
                if importing {
                    "Importing…"
                } else {
                    "Import & unlock"
                },
                (!importing).then_some(Message::ImportSubmitted),
            ),
            ghost("Cancel", (!importing).then_some(Message::ImportCancelled)),
        ]
        .spacing(style::SPACE_MD)
        .align_y(Alignment::Center),
    );

    card_screen(col)
}

#[allow(clippy::too_many_arguments)]
pub fn view_import_unlocked<'a>(
    source_path: &'a str,
    password: &'a str,
    show_password: bool,
    use_current_password: bool,
    has_session_password: bool,
    mode: ImportMode,
    error: Option<&'a str>,
    busy: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let hide_pw = has_session_password && use_current_password;

    let mut col = column![
        text("Import .enc vault").size(style::TITLE_SIZE),
        text("Decrypts a v1 or v2 .enc file and imports its credentials with timestamps and history.")
            .size(style::CAPTION_SIZE)
            .style(style::muted_text),
        import_file_and_password_fields(
            source_path,
            password,
            show_password,
            hide_pw,
            busy,
        ),
    ]
    .spacing(style::SPACE_MD);

    if has_session_password {
        let mut cb = checkbox("Use current master password", use_current_password).size(16);
        if !busy {
            cb = cb.on_toggle(Message::ImportUseCurrentPasswordToggled);
        }
        col = col.push(cb);
    }

    let merge_radio = radio(
        "Merge (keep existing)",
        ImportMode::Merge,
        Some(mode),
        |m| {
            if busy {
                Message::ImportModeSelected(mode)
            } else {
                Message::ImportModeSelected(m)
            }
        },
    )
    .size(16);

    let replace_radio = radio(
        "Replace (backup current first)",
        ImportMode::Replace,
        Some(mode),
        |m| {
            if busy {
                Message::ImportModeSelected(mode)
            } else {
                Message::ImportModeSelected(m)
            }
        },
    )
    .size(16);

    let mode_box =
        container(
            column![
            text("Import mode").size(style::CAPTION_SIZE),
            merge_radio,
            text("Adds new credentials from the file; existing entries stay untouched.")
                .size(style::MICRO_SIZE)
                .style(style::muted_text),
            replace_radio,
            text("Saves an automatic backup snapshot to Versions, then replaces vault credentials.")
                .size(style::MICRO_SIZE)
                .style(style::muted_text),
        ]
            .spacing(style::SPACE_XS),
        )
        .padding(style::SPACE_SM)
        .width(Length::Fill)
        .style(style::surface_panel);

    col = col.push(mode_box);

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

    col = col.push(
        row![
            primary_button(
                if busy {
                    "Importing…"
                } else {
                    "Import credentials"
                },
                (!busy).then_some(Message::ImportSubmitted),
            ),
            ghost("Cancel", (!busy).then_some(Message::ImportCancelled)),
        ]
        .spacing(style::SPACE_MD)
        .align_y(Alignment::Center),
    );

    column![
        subview_header(
            "Import .enc",
            (!busy).then_some(Message::ImportCancelled),
            theme_mode,
        ),
        card_screen(col),
    ]
    .height(Length::Fill)
    .into()
}

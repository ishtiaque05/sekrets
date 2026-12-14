//! Version history snapshot listing and password-verified rollback view.

use iced::widget::{button, column, container, row, scrollable, text, Space};
use iced::{Alignment, Element, Length};
use sekrets_core::{VaultError, VaultFormat, VersionInfo};

use crate::icons;
use crate::screen::Message;
use crate::style::{self, BannerKind, ThemeMode};
use crate::views::{
    password_input_with_toggle, pill_badge, primary_button, subview_header, version_password_id,
};

#[allow(clippy::too_many_arguments)]
pub fn view_versions<'a>(
    versions: &'a [VersionInfo],
    selected_version: Option<usize>,
    version_password: &'a str,
    show_password: bool,
    error: Option<&'a VaultError>,
    busy: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let header = subview_header(
        "Version history",
        (!busy).then_some(Message::NavigateToBrowse),
        theme_mode,
    );

    if versions.is_empty() {
        let empty = container(
            column![
                icons::icon(icons::HISTORY_SVG, 32.0, style::muted_color),
                text("No earlier versions saved yet.")
                    .size(style::HEADING_SIZE),
                text(
                    "Backup snapshots are created automatically before upgrades, imports, master password changes, or version switches.",
                )
                .size(style::BODY_SIZE)
                .style(style::muted_text),
            ]
            .spacing(style::SPACE_SM),
        )
        .padding(style::SPACE_LG)
        .max_width(520.0)
        .style(style::card);

        let body = container(empty)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill);

        return column![header, body].height(Length::Fill).into();
    }

    let mut rows = column![].spacing(style::SPACE_XS);
    for v in versions {
        let is_selected = selected_version == Some(v.number);
        let format_badge = match v.format {
            Some(VaultFormat::V2QuantumHardened) => Some(pill_badge(
                Some(icons::SHIELD_SVG),
                VaultFormat::V2QuantumHardened.short_label().to_string(),
                style::primary_color,
            )),
            Some(VaultFormat::V1LegacyAesGcm) => Some(pill_badge(
                Some(icons::WARNING_SVG),
                VaultFormat::V1LegacyAesGcm.short_label().to_string(),
                style::warning_color,
            )),
            None => None,
        };

        let mut title_row = row![text(format!("Version {}", v.number)).size(style::BODY_SIZE)]
            .spacing(style::SPACE_XS)
            .align_y(Alignment::Center);
        if let Some(badge) = format_badge {
            title_row = title_row.push(badge);
        }

        let row_content = row![
            column![
                title_row,
                text(v.format_modified_local())
                    .size(style::CAPTION_SIZE)
                    .style(style::muted_text),
            ]
            .spacing(3)
            .width(Length::Fill),
            text(if is_selected { "Selected" } else { "Select" })
                .size(style::CAPTION_SIZE)
                .style(if is_selected {
                    style::primary_text
                } else {
                    style::muted_text
                }),
        ]
        .align_y(Alignment::Center);

        let mut btn = button(row_content)
            .width(Length::Fill)
            .padding(style::SPACE_SM)
            .style(if is_selected {
                style::list_row_selected
            } else {
                style::list_row
            });
        if !busy {
            btn = btn.on_press(Message::VersionSelected(v.number));
        }

        rows = rows.push(btn);
    }

    let mut content = column![
        text("Saved backup snapshots").size(style::SUBHEADING_SIZE),
        scrollable(rows).height(Length::Fill),
    ]
    .spacing(style::SPACE_MD);

    if let Some(n) = selected_version {
        let mut prompt_col = column![
            row![
                text(format!("Restore Version {}", n)).size(style::SUBHEADING_SIZE),
                Space::with_width(Length::Fill),
            ],
            text("Enter the master password that was active when this snapshot was saved.")
                .size(style::CAPTION_SIZE)
                .style(style::muted_text),
            password_input_with_toggle(
                "Snapshot master password",
                version_password,
                show_password,
                Some(version_password_id()),
                busy,
                false,
                Message::SwitchVersionPasswordChanged,
                Some(Message::SwitchVersionRequested(n)),
                Message::ToggleVersionShowPassword,
            ),
        ]
        .spacing(style::SPACE_SM);

        if let Some(err) = error {
            prompt_col = prompt_col.push(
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

        prompt_col = prompt_col.push(primary_button(
            if busy {
                "Restoring…"
            } else {
                "Restore selected version"
            },
            (!busy).then_some(Message::SwitchVersionRequested(n)),
        ));

        content = content.push(
            container(prompt_col)
                .padding(style::SPACE_MD)
                .width(Length::Fill)
                .style(style::card),
        );
    } else {
        content = content.push(
            container(
                text("Click any snapshot above to enter its password and restore it.")
                    .size(style::CAPTION_SIZE)
                    .style(style::muted_text),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::surface_panel),
        );
    }

    let body = container(content)
        .padding(style::SPACE_LG)
        .max_width(720.0)
        .width(Length::Fill)
        .height(Length::Fill);

    column![
        header,
        container(body)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}

//! Split master-detail workspace view with health filters, analytics, and interactive history.

use std::collections::BTreeSet;

use iced::widget::{
    button, column, container, horizontal_rule, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Color, Element, Font, Length, Theme};
use sekrets_core::{analyze_password, Credential, Vault, VaultFormat, VaultHealth};

use crate::icons;
use crate::screen::{CopyFeedbackTarget, HealthFilter, Message};
use crate::style::{self, BannerKind, FilterAccent, ThemeMode};
use crate::views::{pill_badge, search_input_id, theme_toggle_button};

fn cmd_prefix() -> &'static str {
    if cfg!(target_os = "macos") {
        "Cmd+"
    } else {
        "Ctrl+"
    }
}

fn header_action_btn<'a>(
    svg_bytes: &'static [u8],
    label: &'a str,
    on_press: Message,
) -> Element<'a, Message> {
    button(
        row![
            icons::icon(svg_bytes, 14.0, style::muted_color),
            text(label).size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XXS)
        .align_y(Alignment::Center),
    )
    .on_press(on_press)
    .padding([style::SPACE_XS, style::SPACE_SM])
    .style(style::ghost_button)
    .into()
}

fn workspace_header<'a>(vault: &Vault, theme_mode: ThemeMode) -> Element<'a, Message> {
    let format_pill = match vault.format() {
        VaultFormat::V2QuantumHardened => pill_badge(
            Some(icons::SHIELD_SVG),
            "PQ-Hardened v2".to_string(),
            style::primary_color,
        ),
        VaultFormat::V1LegacyAesGcm => pill_badge(
            Some(icons::WARNING_SVG),
            "Legacy v1".to_string(),
            style::warning_color,
        ),
    };

    let lock_btn = button(
        row![
            icons::icon(icons::LOCK_SVG, 14.0, style::text_color),
            text("Lock").size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XXS)
        .align_y(Alignment::Center),
    )
    .on_press(Message::LockNow)
    .padding([style::SPACE_XS, style::SPACE_SM])
    .style(style::secondary_button);

    let bar = row![
        icons::brand_emblem(26.0),
        text("Sekrets").size(style::HEADING_SIZE),
        format_pill,
        Space::with_width(Length::Fill),
        header_action_btn(icons::UPLOAD_SVG, "Import .enc", Message::NavigateToImport),
        header_action_btn(icons::HISTORY_SVG, "Versions", Message::NavigateToVersions),
        header_action_btn(
            icons::KEY_SVG,
            "Master Password",
            Message::NavigateToChangeMasterPassword,
        ),
        theme_toggle_button(theme_mode),
        lock_btn,
    ]
    .spacing(style::SPACE_XS)
    .align_y(Alignment::Center);

    container(bar)
        .padding([style::SPACE_SM, style::SPACE_MD])
        .width(Length::Fill)
        .style(style::header_bar)
        .into()
}

fn upgrade_banner<'a>(vault: &Vault) -> Element<'a, Message> {
    let description = if vault.needs_crypto_upgrade() {
        "This vault uses Legacy v1 (AES-256-GCM). Upgrade to Quantum-Hardened v2 (Argon2id + AES-256-GCM + XChaCha20-Poly1305); an automatic backup snapshot is saved in Versions first."
    } else {
        "This vault uses a legacy payload format. Upgrade to structured Quantum-Hardened v2; an automatic backup snapshot is saved in Versions first."
    };

    let content = row![
        icons::icon(icons::WARNING_SVG, 18.0, style::warning_color),
        column![
            text("Upgrade available: Quantum-Hardened v2").size(style::BODY_SIZE),
            text(description)
                .size(style::CAPTION_SIZE)
                .style(style::muted_text),
        ]
        .spacing(2)
        .width(Length::Fill),
        button(text("Upgrade to v2").size(style::CAPTION_SIZE))
            .on_press(Message::UpgradeToV2Requested)
            .padding([style::SPACE_XS, style::SPACE_SM])
            .style(button::primary),
        button(text("Dismiss").size(style::CAPTION_SIZE))
            .on_press(Message::DismissUpgradeBanner)
            .padding([style::SPACE_XS, style::SPACE_SM])
            .style(style::ghost_button),
    ]
    .spacing(style::SPACE_SM)
    .align_y(Alignment::Center);

    container(content)
        .padding([style::SPACE_SM, style::SPACE_MD])
        .width(Length::Fill)
        .style(style::banner(BannerKind::Warning))
        .into()
}

fn health_filter_chip<'a>(
    label: String,
    target: HealthFilter,
    active_filter: HealthFilter,
    accent: FilterAccent,
) -> Element<'a, Message> {
    button(text(label).size(style::CAPTION_SIZE))
        .on_press(Message::HealthFilterChanged(target))
        .padding([4.0, 12.0])
        .style(style::filter_chip(active_filter == target, accent))
        .into()
}

fn health_bar<'a>(health: &VaultHealth, active_filter: HealthFilter) -> Element<'a, Message> {
    let score = health.health_score;
    let score_pill = container(
        row![
            icons::icon(icons::SHIELD_SVG, 14.0, move |t| {
                style::health_score_color(t, score)
            }),
            text(format!("Health {}%", score)).size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XXS)
        .align_y(Alignment::Center),
    )
    .padding([4.0, 10.0])
    .style(move |theme| {
        let color = style::health_score_color(theme, score);
        container::Style {
            background: Some(iced::Background::Color(color.scale_alpha(0.14))),
            text_color: Some(color),
            border: iced::Border {
                width: 1.0,
                radius: 999.0.into(),
                color: color.scale_alpha(0.32),
            },
            ..container::Style::default()
        }
    });

    let chips = row![
        score_pill,
        Space::with_width(style::SPACE_XS),
        health_filter_chip(
            format!("All ({})", health.total),
            HealthFilter::All,
            active_filter,
            FilterAccent::Neutral,
        ),
        health_filter_chip(
            format!("Weak ({})", health.weak_count),
            HealthFilter::Weak,
            active_filter,
            FilterAccent::Danger,
        ),
        health_filter_chip(
            format!("Reused ({})", health.reused_keys.len()),
            HealthFilter::Reused,
            active_filter,
            FilterAccent::Warning,
        ),
        health_filter_chip(
            format!("Stale >90d ({})", health.stale_keys.len()),
            HealthFilter::Stale,
            active_filter,
            FilterAccent::Info,
        ),
        Space::with_width(Length::Fill),
        text(format!("{} strong", health.strong_count))
            .size(style::CAPTION_SIZE)
            .style(style::muted_text),
    ]
    .spacing(style::SPACE_XS)
    .align_y(Alignment::Center);

    container(chips)
        .padding([style::SPACE_XS, style::SPACE_MD])
        .width(Length::Fill)
        .style(style::header_bar)
        .into()
}

fn sidebar<'a>(
    vault: &'a Vault,
    results: &[&'a Credential],
    query: &'a str,
    filter: HealthFilter,
    selected: Option<&(String, String)>,
) -> Element<'a, Message> {
    let mut search_box = row![
        icons::icon(icons::SEARCH_SVG, 15.0, style::muted_color),
        text_input("Search…", query)
            .id(search_input_id())
            .on_input(Message::SearchChanged)
            .padding([6.0, 6.0])
            .width(Length::Fill),
    ]
    .spacing(style::SPACE_XXS)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    if !query.is_empty() {
        search_box = search_box.push(
            button(icons::icon(icons::CLOSE_SVG, 14.0, style::muted_color))
                .on_press(Message::SearchChanged(String::new()))
                .padding([4.0, 6.0])
                .style(style::icon_button),
        );
    }

    let new_btn = button(
        row![
            icons::icon(icons::PLUS_SVG, 14.0, style::primary_button_text),
            text("New").size(style::CAPTION_SIZE),
        ]
        .spacing(style::SPACE_XXS)
        .align_y(Alignment::Center),
    )
    .on_press(Message::NavigateToAdd)
    .padding([7.0, 12.0])
    .style(button::primary);

    let controls = row![search_box, new_btn]
        .spacing(style::SPACE_XS)
        .align_y(Alignment::Center);

    let total = vault.count();
    let count_caption = if query.is_empty() && filter == HealthFilter::All {
        format!("{} credential{}", total, if total == 1 { "" } else { "s" })
    } else {
        format!("{} of {}", results.len(), total)
    };

    let mut list = column![].spacing(style::SPACE_XXS);
    if results.is_empty() {
        let empty_msg = if total == 0 {
            "No credentials yet. Click + New to add one."
        } else {
            "No credentials match your filter."
        };
        list = list.push(
            container(
                column![text(empty_msg)
                    .size(style::CAPTION_SIZE)
                    .style(style::muted_text),]
                .spacing(style::SPACE_XS),
            )
            .padding(style::SPACE_SM),
        );
        if total > 0 && (!query.is_empty() || filter != HealthFilter::All) {
            list = list.push(
                button(text("Reset search & filter").size(style::CAPTION_SIZE))
                    .on_press(Message::ResetFilters)
                    .padding([4.0, 8.0])
                    .style(style::ghost_button),
            );
        }
    } else {
        for cred in results {
            let is_selected =
                selected.is_some_and(|(a, u)| a == &cred.account && u == &cred.username);
            let analysis = analyze_password(&cred.password, &[&cred.account, &cred.username]);
            let dot = container(Space::new(8.0, 8.0)).style(style::dot_indicator(analysis.score));

            let row_content = row![
                dot,
                column![
                    text(cred.account.clone()).size(style::BODY_SIZE),
                    text(cred.username.clone())
                        .size(style::CAPTION_SIZE)
                        .style(style::muted_text),
                ]
                .spacing(2)
                .width(Length::Fill),
                text(cred.format_relative_age())
                    .size(style::MICRO_SIZE)
                    .style(style::muted_text),
            ]
            .spacing(style::SPACE_SM)
            .align_y(Alignment::Center);

            list = list.push(
                button(row_content)
                    .on_press(Message::CredentialSelected(
                        cred.account.clone(),
                        cred.username.clone(),
                    ))
                    .width(Length::Fill)
                    .padding([style::SPACE_XS, style::SPACE_SM])
                    .style(if is_selected {
                        style::list_row_selected
                    } else {
                        style::list_row
                    }),
            );
        }
    }

    let inner = column![
        controls,
        text(count_caption)
            .size(style::MICRO_SIZE)
            .style(style::muted_text),
        scrollable(list).height(Length::Fill),
    ]
    .spacing(style::SPACE_SM)
    .padding(style::SPACE_MD)
    .height(Length::Fill);

    container(inner)
        .width(Length::Fixed(style::SIDEBAR_WIDTH))
        .height(Length::Fill)
        .style(style::sidebar)
        .into()
}

fn empty_detail_pane<'a>(vault: &Vault, health: &VaultHealth) -> Element<'a, Message> {
    let prefix = cmd_prefix();
    let health_score = health.health_score;

    let stats_row = row![
        stat_card("Total", format!("{}", health.total), style::text_color),
        stat_card("Health", format!("{}%", health_score), move |t| {
            style::health_score_color(t, health_score)
        },),
        stat_card(
            "Weak",
            format!("{}", health.weak_count),
            if health.weak_count > 0 {
                style::danger_color
            } else {
                style::muted_color
            },
        ),
        stat_card(
            "Reused",
            format!("{}", health.reused_keys.len()),
            if health.reused_keys.is_empty() {
                style::muted_color
            } else {
                style::warning_color
            },
        ),
    ]
    .spacing(style::SPACE_SM);

    let shortcuts = container(
        column![
            text("Keyboard shortcuts").size(style::SUBHEADING_SIZE),
            shortcut_row(format!("{prefix}F"), "Focus search"),
            shortcut_row(format!("{prefix}N"), "New credential"),
            shortcut_row(format!("{prefix}L"), "Lock vault"),
            shortcut_row("Up / Down".to_string(), "Navigate credentials"),
            shortcut_row("Esc".to_string(), "Clear search or close form"),
        ]
        .spacing(style::SPACE_XS),
    )
    .padding(style::SPACE_MD)
    .width(Length::Fill)
    .style(style::surface_panel);

    let title = if vault.count() == 0 {
        "Your vault is ready"
    } else {
        "Select a credential"
    };
    let subtitle = if vault.count() == 0 {
        "Add your first credential or import an existing sekrets .enc backup."
    } else {
        "Pick an item from the sidebar to inspect, copy, or review password history."
    };

    let actions = row![
        button(
            row![
                icons::icon(icons::PLUS_SVG, 15.0, style::primary_button_text),
                text("Add credential").size(style::CAPTION_SIZE),
            ]
            .spacing(style::SPACE_XS)
            .align_y(Alignment::Center),
        )
        .on_press(Message::NavigateToAdd)
        .padding([style::SPACE_XS, style::SPACE_MD])
        .style(button::primary),
        button(
            row![
                icons::icon(icons::UPLOAD_SVG, 15.0, style::text_color),
                text("Import .enc").size(style::CAPTION_SIZE),
            ]
            .spacing(style::SPACE_XS)
            .align_y(Alignment::Center),
        )
        .on_press(Message::NavigateToImport)
        .padding([style::SPACE_XS, style::SPACE_MD])
        .style(style::secondary_button),
    ]
    .spacing(style::SPACE_SM);

    let body = column![
        text(title).size(style::TITLE_SIZE),
        text(subtitle)
            .size(style::BODY_SIZE)
            .style(style::muted_text),
        actions,
        stats_row,
        shortcuts,
    ]
    .spacing(style::SPACE_MD)
    .padding(style::SPACE_LG)
    .width(Length::Fill);

    scrollable(body)
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn stat_card<'a>(
    label: &'a str,
    value: String,
    color_fn: impl Fn(&Theme) -> Color + 'a,
) -> Element<'a, Message> {
    container(
        column![
            text(label).size(style::MICRO_SIZE).style(style::muted_text),
            text(value)
                .size(style::HEADING_SIZE)
                .style(move |theme| text::Style {
                    color: Some(color_fn(theme)),
                }),
        ]
        .spacing(2),
    )
    .padding(style::SPACE_SM)
    .width(Length::Fill)
    .style(style::surface_panel)
    .into()
}

fn shortcut_row<'a>(keys: String, desc: &'a str) -> Element<'a, Message> {
    row![
        container(text(keys).font(Font::MONOSPACE).size(style::MICRO_SIZE),)
            .padding([2.0, 6.0])
            .style(style::path_pill),
        text(desc)
            .size(style::CAPTION_SIZE)
            .style(style::muted_text),
    ]
    .spacing(style::SPACE_SM)
    .align_y(Alignment::Center)
    .into()
}

fn credential_detail_pane<'a>(
    vault: &Vault,
    cred: &Credential,
    revealed: bool,
    history_revealed: &BTreeSet<usize>,
    copied_feedback: Option<CopyFeedbackTarget>,
) -> Element<'a, Message> {
    let user_copied = copied_feedback == Some(CopyFeedbackTarget::Username);
    let pw_copied = copied_feedback == Some(CopyFeedbackTarget::Password);

    let header = row![
        column![
            text(cred.account.clone()).size(style::TITLE_SIZE),
            row![
                text(cred.username.clone())
                    .size(style::BODY_SIZE)
                    .style(style::muted_text),
                button(
                    row![
                        icons::icon(
                            if user_copied {
                                icons::CHECK_SVG
                            } else {
                                icons::COPY_SVG
                            },
                            13.0,
                            if user_copied {
                                style::success_color
                            } else {
                                style::muted_color
                            },
                        ),
                        text(if user_copied {
                            "Copied ✓"
                        } else {
                            "Copy username"
                        })
                        .size(style::MICRO_SIZE),
                    ]
                    .spacing(style::SPACE_XXS)
                    .align_y(Alignment::Center),
                )
                .on_press(Message::CopyUsername(cred.username.clone()))
                .padding([3.0, 8.0])
                .style(style::ghost_button),
            ]
            .spacing(style::SPACE_XS)
            .align_y(Alignment::Center),
        ]
        .spacing(style::SPACE_XXS)
        .width(Length::Fill),
        button(
            row![
                icons::icon(icons::EDIT_SVG, 14.0, style::text_color),
                text("Edit").size(style::CAPTION_SIZE),
            ]
            .spacing(style::SPACE_XXS)
            .align_y(Alignment::Center),
        )
        .on_press(Message::NavigateToEdit(
            cred.account.clone(),
            cred.username.clone(),
        ))
        .padding([style::SPACE_XS, style::SPACE_MD])
        .style(style::secondary_button),
        Space::with_width(style::SPACE_XS),
        button(
            row![
                icons::icon(icons::TRASH_SVG, 14.0, style::danger_button_text),
                text("Delete").size(style::CAPTION_SIZE),
            ]
            .spacing(style::SPACE_XXS)
            .align_y(Alignment::Center),
        )
        .on_press(Message::DeleteRequested(
            cred.account.clone(),
            cred.username.clone(),
        ))
        .padding([style::SPACE_XS, style::SPACE_MD])
        .style(button::danger),
    ]
    .align_y(Alignment::Center)
    .spacing(style::SPACE_XS);

    let password_display = if revealed {
        cred.password.clone()
    } else {
        "••••••••••••".to_string()
    };

    let password_chip = container(
        row![
            text(password_display)
                .font(Font::MONOSPACE)
                .size(style::PASSWORD_SIZE)
                .width(Length::Fill),
            button(
                row![
                    icons::icon(
                        if revealed {
                            icons::EYE_OFF_SVG
                        } else {
                            icons::EYE_SVG
                        },
                        16.0,
                        style::muted_color,
                    ),
                    text(if revealed { "Hide" } else { "Show" }).size(style::CAPTION_SIZE),
                ]
                .spacing(style::SPACE_XXS)
                .align_y(Alignment::Center),
            )
            .on_press(Message::RevealToggled)
            .padding([style::SPACE_XS, style::SPACE_SM])
            .style(style::ghost_button),
            button(
                row![
                    icons::icon(
                        if pw_copied {
                            icons::CHECK_SVG
                        } else {
                            icons::COPY_SVG
                        },
                        15.0,
                        if pw_copied {
                            style::success_color
                        } else {
                            style::text_color
                        },
                    ),
                    text(if pw_copied { "Copied ✓" } else { "Copy" }).size(style::CAPTION_SIZE),
                ]
                .spacing(style::SPACE_XXS)
                .align_y(Alignment::Center),
            )
            .on_press(Message::CopyPassword(cred.password.clone()))
            .padding([style::SPACE_XS, style::SPACE_SM])
            .style(style::secondary_button),
        ]
        .spacing(style::SPACE_XS)
        .align_y(Alignment::Center),
    )
    .padding(style::SPACE_MD)
    .width(Length::Fill)
    .style(style::password_chip);

    let analytics_card = detail_analytics_card(vault, cred);
    let history_card = detail_history_card(cred, history_revealed, copied_feedback);

    let content = column![header, password_chip, analytics_card, history_card]
        .spacing(style::SPACE_MD)
        .padding(style::SPACE_LG)
        .width(Length::Fill);

    scrollable(content)
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn detail_analytics_card<'a>(vault: &Vault, cred: &Credential) -> Element<'a, Message> {
    let analysis = analyze_password(&cred.password, &[&cred.account, &cred.username]);
    let score = analysis.score;
    let lit = (usize::from(score) + 1).min(5);

    let mut segments = row![].spacing(style::SPACE_XXS);
    for idx in 0..5 {
        segments = segments.push(
            container(Space::new(Length::Fill, 6.0))
                .width(Length::Fill)
                .style(style::strength_segment(idx < lit, score)),
        );
    }

    let mut col = column![
        row![
            text("Strength & Usage").size(style::SUBHEADING_SIZE),
            Space::with_width(Length::Fill),
            text(analysis.label)
                .size(style::CAPTION_SIZE)
                .style(move |t| text::Style {
                    color: Some(style::strength_color(t, score)),
                }),
        ]
        .align_y(Alignment::Center),
        segments,
        text(format!(
            "Estimated offline crack time: {}",
            analysis.crack_time_display
        ))
        .size(style::CAPTION_SIZE)
        .style(style::muted_text),
    ]
    .spacing(style::SPACE_XS);

    if score <= 2 {
        if let Some(warning) = analysis.warning {
            col = col.push(
                text(warning)
                    .size(style::CAPTION_SIZE)
                    .style(style::warning_text),
            );
        }
        for suggestion in analysis.suggestions.iter().take(2) {
            col = col.push(
                text(format!("• {}", suggestion))
                    .size(style::CAPTION_SIZE)
                    .style(style::muted_text),
            );
        }
    }

    let reuse_count = vault.reuse_count_for(&cred.account, &cred.username);
    if reuse_count > 0 {
        col = col.push(
            container(
                row![
                    icons::icon(icons::WARNING_SVG, 15.0, style::warning_color),
                    text(format!(
                        "Reused across {} other credential{} — consider generating a unique password.",
                        reuse_count,
                        if reuse_count == 1 { "" } else { "s" }
                    ))
                    .size(style::CAPTION_SIZE),
                ]
                .spacing(style::SPACE_XS)
                .align_y(Alignment::Center),
            )
            .padding(style::SPACE_XS)
            .width(Length::Fill)
            .style(style::banner(BannerKind::Warning)),
        );
    }

    if let Some(days) = cred.age_days() {
        if days > 90 {
            col = col.push(
                text(format!(
                    "Password is {} days old (>90 days). Consider rotating it.",
                    days
                ))
                .size(style::CAPTION_SIZE)
                .style(|theme| text::Style {
                    color: Some(style::info_color(theme)),
                }),
            );
        }
    }

    let change_count = cred.change_count();
    col = col.push(horizontal_rule(1)).push(
        row![
            column![
                text("Last changed")
                    .size(style::MICRO_SIZE)
                    .style(style::muted_text),
                text(format!(
                    "{} ({})",
                    cred.format_ts_local(),
                    cred.format_relative_age()
                ))
                .size(style::CAPTION_SIZE),
            ]
            .spacing(2)
            .width(Length::Fill),
            column![
                text("History")
                    .size(style::MICRO_SIZE)
                    .style(style::muted_text),
                text(format!(
                    "{} previous password{}",
                    change_count,
                    if change_count == 1 { "" } else { "s" }
                ))
                .size(style::CAPTION_SIZE),
            ]
            .spacing(2),
        ]
        .spacing(style::SPACE_MD),
    );

    container(col)
        .padding(style::SPACE_MD)
        .width(Length::Fill)
        .style(style::surface_panel)
        .into()
}

fn detail_history_card<'a>(
    cred: &Credential,
    history_revealed: &BTreeSet<usize>,
    copied_feedback: Option<CopyFeedbackTarget>,
) -> Element<'a, Message> {
    let mut col = column![row![
        text("Password history").size(style::SUBHEADING_SIZE),
        Space::with_width(Length::Fill),
        text(format!("{} recorded", cred.history.len()))
            .size(style::CAPTION_SIZE)
            .style(style::muted_text),
    ]
    .align_y(Alignment::Center),]
    .spacing(style::SPACE_SM);

    if cred.history.is_empty() {
        col = col.push(
            text("No previous passwords recorded yet.")
                .size(style::CAPTION_SIZE)
                .style(style::muted_text),
        );
    } else {
        for (idx, entry) in cred.history.iter().enumerate() {
            let is_revealed = history_revealed.contains(&idx);
            let is_copied = copied_feedback == Some(CopyFeedbackTarget::History(idx));
            let analysis = analyze_password(&entry.password, &[&cred.account, &cred.username]);
            let score = analysis.score;

            let pw_text = if is_revealed {
                entry.password.clone()
            } else {
                "••••••••".to_string()
            };

            let entry_row = container(
                row![
                    column![
                        row![
                            text(format!("v{}", idx + 1))
                                .font(Font::MONOSPACE)
                                .size(style::CAPTION_SIZE)
                                .style(style::muted_text),
                            text(analysis.label)
                                .size(style::MICRO_SIZE)
                                .style(move |t| text::Style {
                                    color: Some(style::strength_color(t, score)),
                                }),
                            text(format!("· {}", entry.format_relative_age()))
                                .size(style::MICRO_SIZE)
                                .style(style::muted_text),
                        ]
                        .spacing(style::SPACE_XS)
                        .align_y(Alignment::Center),
                        text(pw_text).font(Font::MONOSPACE).size(style::BODY_SIZE),
                        text(entry.format_ts_local())
                            .size(style::MICRO_SIZE)
                            .style(style::muted_text),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                    button(
                        row![
                            icons::icon(
                                if is_revealed {
                                    icons::EYE_OFF_SVG
                                } else {
                                    icons::EYE_SVG
                                },
                                15.0,
                                style::muted_color,
                            ),
                            text(if is_revealed { "Hide" } else { "Reveal" })
                                .size(style::MICRO_SIZE),
                        ]
                        .spacing(style::SPACE_XXS)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::HistoryRevealToggled(idx))
                    .padding([4.0, 8.0])
                    .style(style::ghost_button),
                    button(
                        row![
                            icons::icon(
                                if is_copied {
                                    icons::CHECK_SVG
                                } else {
                                    icons::COPY_SVG
                                },
                                14.0,
                                if is_copied {
                                    style::success_color
                                } else {
                                    style::text_color
                                },
                            ),
                            text(if is_copied { "Copied ✓" } else { "Copy" })
                                .size(style::MICRO_SIZE),
                        ]
                        .spacing(style::SPACE_XXS)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::CopyHistoryPassword(idx, entry.password.clone()))
                    .padding([4.0, 8.0])
                    .style(style::secondary_button),
                ]
                .spacing(style::SPACE_XS)
                .align_y(Alignment::Center),
            )
            .padding(style::SPACE_SM)
            .width(Length::Fill)
            .style(style::card);

            col = col.push(entry_row);
        }
    }

    container(col)
        .padding(style::SPACE_MD)
        .width(Length::Fill)
        .style(style::surface_panel)
        .into()
}

#[allow(clippy::too_many_arguments)]
pub fn view_workspace<'a>(
    vault: &'a Vault,
    query: &'a str,
    filter: HealthFilter,
    selected: Option<&(String, String)>,
    revealed: bool,
    history_revealed: &BTreeSet<usize>,
    copied_feedback: Option<CopyFeedbackTarget>,
    upgrade_banner_dismissed: bool,
    theme_mode: ThemeMode,
) -> Element<'a, Message> {
    let health = vault.health_summary();
    let results = filter_credentials(vault, query, filter, &health);

    let mut root = column![workspace_header(vault, theme_mode)];

    if (vault.needs_crypto_upgrade() || vault.needs_migration()) && !upgrade_banner_dismissed {
        root = root.push(
            container(upgrade_banner(vault))
                .padding([style::SPACE_XS, style::SPACE_MD])
                .width(Length::Fill),
        );
    }

    root = root.push(health_bar(&health, filter));

    let detail = match selected.and_then(|k| vault.get(&k.0, &k.1)) {
        Some(cred) => {
            credential_detail_pane(vault, cred, revealed, history_revealed, copied_feedback)
        }
        None => empty_detail_pane(vault, &health),
    };

    let split = row![sidebar(vault, &results, query, filter, selected), detail,]
        .height(Length::Fill)
        .width(Length::Fill);

    root = root.push(split);
    root.height(Length::Fill).width(Length::Fill).into()
}

/// Filters `vault.search(query)` according to the active [`HealthFilter`].
pub fn filter_credentials<'a>(
    vault: &'a Vault,
    query: &str,
    filter: HealthFilter,
    health: &VaultHealth,
) -> Vec<&'a Credential> {
    vault
        .search(query)
        .into_iter()
        .filter(|cred| match filter {
            HealthFilter::All => true,
            HealthFilter::Weak => health
                .weak_keys
                .contains(&(cred.account.clone(), cred.username.clone())),
            HealthFilter::Reused => health
                .reused_keys
                .contains(&(cred.account.clone(), cred.username.clone())),
            HealthFilter::Stale => health
                .stale_keys
                .contains(&(cred.account.clone(), cred.username.clone())),
        })
        .collect()
}

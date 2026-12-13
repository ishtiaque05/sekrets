//! Application state machine, keyboard shortcuts, async task orchestration, and tests.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use iced::keyboard::key::Named;
use iced::keyboard::{Key, Modifiers};
use iced::widget::{column, text_input};
use iced::{Element, Length, Task};
use sekrets_core::encryption::encryptor::ENCRYPTED_FILENAME;
use sekrets_core::helpers::directories::get_encrypted_file_path;
use sekrets_core::{
    GeneratorOptions, ImportMode, ImportSummary, PasswordGenerator, Vault, VaultError, VersionInfo,
};
use zeroize::{Zeroize, Zeroizing};

use crate::style::{self, ThemeMode};
use crate::views;

/// Idle time before an active vault session automatically locks and drops secrets from memory.
pub const AUTO_LOCK_TIMEOUT: Duration = Duration::from_secs(300);

/// Delay before a password copied by Sekrets is verified and cleared from the clipboard.
pub const CLIPBOARD_CLEAR_DELAY: Duration = Duration::from_secs(25);

/// Lifetime of transient status bar toast notifications.
pub const TOAST_DURATION: Duration = Duration::from_secs(4);

/// Duration for which a `"Copied ✓"` button indicator remains visible.
const COPY_FEEDBACK_DURATION: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HealthFilter {
    #[default]
    All,
    Weak,
    Reused,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyFeedbackTarget {
    Password,
    Username,
    History(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkingKind {
    SavingCredential,
    DeletingCredential,
    ChangingMasterPassword,
    SwitchingVersion,
    ImportingVault,
    UpgradingToV2,
}

#[allow(clippy::large_enum_variant)]
pub enum Screen {
    Locating,
    NoVaultFound {
        path: PathBuf,
        password: Zeroizing<String>,
        confirm: Zeroizing<String>,
        show_password: bool,
        show_confirm: bool,
        error: Option<String>,
        creating: bool,
    },
    Locked {
        path: PathBuf,
        password: Zeroizing<String>,
        show_password: bool,
        error: Option<VaultError>,
        notice: Option<String>,
        unlocking: bool,
    },
    ImportBeforeUnlock {
        return_to_existing_vault: bool,
        vault_path: PathBuf,
        source_path: String,
        password: Zeroizing<String>,
        show_password: bool,
        error: Option<String>,
        importing: bool,
    },
    MigrationPrompt {
        vault: Vault,
        vault_path: PathBuf,
        session_password: Option<Zeroizing<String>>,
        last_activity: Instant,
    },
    Migrating {
        vault_path: PathBuf,
        session_password: Option<Zeroizing<String>>,
        last_activity: Instant,
    },
    Unlocked {
        vault: Vault,
        vault_path: PathBuf,
        session_password: Option<Zeroizing<String>>,
        view: UnlockedView,
        last_activity: Instant,
        upgrade_banner_dismissed: bool,
    },
    /// Holds view state while an async disk/Argon2 operation holds ownership of `Vault`.
    /// Tracks `last_activity` so auto-lock and manual lock are honored even in flight.
    Working {
        vault_path: PathBuf,
        session_password: Option<Zeroizing<String>>,
        last_activity: Instant,
        upgrade_banner_dismissed: bool,
        op: WorkingKind,
        view: Box<UnlockedView>,
    },
}

impl std::fmt::Debug for Screen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Screen")
    }
}

pub enum UnlockedView {
    Browse {
        query: String,
        filter: HealthFilter,
        selected: Option<(String, String)>,
        revealed: bool,
        history_revealed: BTreeSet<usize>,
        copied_feedback: Option<(CopyFeedbackTarget, Instant)>,
    },
    Edit {
        key: Option<(String, String)>,
        account: String,
        username: String,
        password: Zeroizing<String>,
        show_password: bool,
        generator: GeneratorOptions,
        return_query: String,
        return_filter: HealthFilter,
        return_selected: Option<(String, String)>,
        error: Option<VaultError>,
    },
    DeleteConfirm {
        key: (String, String),
        return_query: String,
        return_filter: HealthFilter,
        error: Option<VaultError>,
    },
    ChangeMasterPassword {
        new: Zeroizing<String>,
        confirm: Zeroizing<String>,
        show_new: bool,
        show_confirm: bool,
        return_query: String,
        return_filter: HealthFilter,
        return_selected: Option<(String, String)>,
        error: Option<VaultError>,
    },
    Versions {
        versions: Vec<VersionInfo>,
        selected_version: Option<usize>,
        version_password: Zeroizing<String>,
        show_password: bool,
        return_query: String,
        return_filter: HealthFilter,
        return_selected: Option<(String, String)>,
        error: Option<VaultError>,
    },
    Import {
        source_path: String,
        password: Zeroizing<String>,
        show_password: bool,
        use_current_password: bool,
        mode: ImportMode,
        return_query: String,
        return_filter: HealthFilter,
        return_selected: Option<(String, String)>,
        error: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub enum Message {
    Located(Option<PathBuf>),
    // Auth
    PasswordChanged(String),
    ToggleLockShowPassword,
    UnlockSubmitted,
    UnlockCompleted(Result<Vault, VaultError>),
    CreatePasswordChanged(String),
    CreateConfirmChanged(String),
    ToggleCreateShowPassword,
    ToggleCreateShowConfirm,
    CreateFocusConfirm,
    CreateSubmitted,
    CreateCompleted(Result<Vault, VaultError>),
    // Legacy format migration prompt
    MigrateAccepted,
    MigrateDeclined,
    MigrateCompleted(Vault, Result<(), VaultError>),
    // One-click v1 -> v2 upgrade banner
    UpgradeToV2Requested,
    UpgradeToV2Completed(Vault, Result<Option<usize>, VaultError>),
    DismissUpgradeBanner,
    // Theme & session locking
    ToggleTheme,
    LockNow,
    // Workspace browse
    SearchChanged(String),
    HealthFilterChanged(HealthFilter),
    ResetFilters,
    CredentialSelected(String, String),
    RevealToggled,
    HistoryRevealToggled(usize),
    CopyPassword(String),
    CopyHistoryPassword(usize, String),
    CopyUsername(String),
    ClearClipboardNow,
    NavigateToBrowse,
    // Add / Edit credential
    NavigateToAdd,
    NavigateToEdit(String, String),
    EditAccountChanged(String),
    EditUsernameChanged(String),
    EditPasswordChanged(String),
    ToggleEditShowPassword,
    GeneratorLengthChanged(usize),
    GeneratorUpperToggled(bool),
    GeneratorLowerToggled(bool),
    GeneratorDigitsToggled(bool),
    GeneratorSymbolsToggled(bool),
    GeneratePassword,
    EditSubmitted,
    EditCompleted(Vault, Result<(String, String), VaultError>),
    // Delete confirm
    DeleteRequested(String, String),
    DeleteConfirmed,
    DeleteCancelled,
    DeleteCompleted(Vault, Result<(), VaultError>),
    // Change master password
    NavigateToChangeMasterPassword,
    ChangeMpNewChanged(String),
    ChangeMpConfirmChanged(String),
    ToggleChangeMpShowNew,
    ToggleChangeMpShowConfirm,
    ChangeMpSubmitted,
    ChangeMpCompleted(Vault, Result<(), VaultError>),
    // Versions
    NavigateToVersions,
    VersionSelected(usize),
    SwitchVersionPasswordChanged(String),
    ToggleVersionShowPassword,
    SwitchVersionRequested(usize),
    SwitchVersionCompleted(Vault, Result<(), VaultError>),
    // .enc import (pre-unlock and unlocked)
    NavigateToImportBeforeUnlock,
    NavigateToImport,
    ImportBrowseClicked,
    ImportFilePicked(Option<PathBuf>),
    ImportPathChanged(String),
    ImportPasswordChanged(String),
    ToggleImportShowPassword,
    ImportUseCurrentPasswordToggled(bool),
    ImportModeSelected(ImportMode),
    ImportSubmitted,
    ImportBeforeUnlockCompleted(Result<(Vault, ImportSummary, PathBuf), VaultError>),
    ImportUnlockedCompleted(Vault, Result<ImportSummary, VaultError>),
    ImportCancelled,
    // Keyboard shortcuts & focus
    ShortcutFocusSearch,
    ShortcutNewCredential,
    EscapePressed,
    FocusCycle {
        reverse: bool,
    },
    SelectAdjacentCredential(isize),
    // Clipboard timer & tick
    ClipboardCheckedForClear {
        expected: String,
        current: Option<String>,
    },
    Tick,
}

/// Runs a blocking CPU/disk operation off the UI thread when inside a Tokio runtime,
/// and inline when driven by headless unit tests without a runtime.
pub fn run_blocking<F, T, M>(f: F, map: fn(T) -> M) -> Task<M>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
    M: Send + 'static,
{
    Task::perform(
        async move {
            if tokio::runtime::Handle::try_current().is_ok() {
                tokio::task::spawn_blocking(f)
                    .await
                    .expect("blocking worker panicked")
            } else {
                f()
            }
        },
        map,
    )
}

/// Returns true once `delay` has elapsed since `copied_at`, as measured against `now`.
pub fn should_clear_clipboard(copied_at: Instant, now: Instant, delay: Duration) -> bool {
    now.duration_since(copied_at) >= delay
}

/// Returns true once `timeout` has elapsed since `last_activity`, as measured against `now`.
pub fn should_lock(last_activity: Instant, now: Instant, timeout: Duration) -> bool {
    now.duration_since(last_activity) >= timeout
}

fn default_vault_path() -> PathBuf {
    get_encrypted_file_path(ENCRYPTED_FILENAME)
}

fn browse_view(
    query: String,
    filter: HealthFilter,
    selected: Option<(String, String)>,
) -> UnlockedView {
    UnlockedView::Browse {
        query,
        filter,
        selected,
        revealed: false,
        history_revealed: BTreeSet::new(),
        copied_feedback: None,
    }
}

fn enter_unlocked_or_migration(
    vault: Vault,
    vault_path: PathBuf,
    session_password: Option<Zeroizing<String>>,
) -> Screen {
    if vault.needs_migration() {
        Screen::MigrationPrompt {
            vault,
            vault_path,
            session_password,
            last_activity: Instant::now(),
        }
    } else {
        unlocked_browse(vault, vault_path, session_password, false, None)
    }
}

fn unlocked_browse(
    vault: Vault,
    vault_path: PathBuf,
    session_password: Option<Zeroizing<String>>,
    upgrade_banner_dismissed: bool,
    selected: Option<(String, String)>,
) -> Screen {
    Screen::Unlocked {
        vault,
        vault_path,
        session_password,
        view: browse_view(String::new(), HealthFilter::All, selected),
        last_activity: Instant::now(),
        upgrade_banner_dismissed,
    }
}

fn locked_screen(path: PathBuf, notice: Option<String>) -> Screen {
    Screen::Locked {
        path,
        password: Zeroizing::new(String::new()),
        show_password: false,
        error: None,
        notice,
        unlocking: false,
    }
}

fn format_import_toast(summary: &ImportSummary, mode: Option<ImportMode>) -> String {
    match mode {
        None => match summary.backup_slot {
            Some(slot) => format!(
                "Imported {} credential(s) from {} (previous vault backed up as v{})",
                summary.imported,
                summary.source_format.label(),
                slot
            ),
            None => format!(
                "Imported {} credential(s) from {}",
                summary.imported,
                summary.source_format.label()
            ),
        },
        Some(ImportMode::Merge) => format!(
            "Merged {} credential(s), skipped {} existing (from {})",
            summary.imported,
            summary.skipped_existing,
            summary.source_format.short_label()
        ),
        Some(ImportMode::Replace) => match summary.backup_slot {
            Some(slot) => format!(
                "Replaced vault with {} credential(s) from {} (backup saved as v{})",
                summary.imported,
                summary.source_format.short_label(),
                slot
            ),
            None => format!(
                "Replaced vault with {} credential(s) from {}",
                summary.imported,
                summary.source_format.short_label()
            ),
        },
    }
}

/// Maps keyboard events to application messages, including shortcuts while text inputs are focused.
pub fn handle_key_press(key: Key, modifiers: Modifiers, ignored: bool) -> Option<Message> {
    if modifiers.command() && !modifiers.alt() {
        if let Key::Character(c) = key.as_ref() {
            if c.eq_ignore_ascii_case("f") {
                return Some(Message::ShortcutFocusSearch);
            }
            if c.eq_ignore_ascii_case("n") {
                return Some(Message::ShortcutNewCredential);
            }
            if c.eq_ignore_ascii_case("l") {
                return Some(Message::LockNow);
            }
        }
    }

    match key.as_ref() {
        Key::Named(Named::Escape) => Some(Message::EscapePressed),
        Key::Named(Named::Tab) if ignored => Some(Message::FocusCycle {
            reverse: modifiers.shift(),
        }),
        Key::Named(Named::ArrowDown) if ignored => Some(Message::SelectAdjacentCredential(1)),
        Key::Named(Named::ArrowUp) if ignored => Some(Message::SelectAdjacentCredential(-1)),
        _ => None,
    }
}

fn handle_keyboard_event(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) = event
    else {
        return None;
    };
    handle_key_press(key, modifiers, status == iced::event::Status::Ignored)
}

#[derive(Default)]
pub struct SekretsApp {
    pub screen: Option<Screen>,
    pub theme_mode: ThemeMode,
    /// Stored at top level so delayed clipboard wiping fires even after auto-lock or manual lock.
    pub clipboard_copied_at: Option<(Instant, Zeroizing<String>)>,
    pub toast: Option<(String, Instant)>,
}

struct UnlockedState {
    vault: Vault,
    vault_path: PathBuf,
    session_password: Option<Zeroizing<String>>,
    view: UnlockedView,
    last_activity: Instant,
    upgrade_banner_dismissed: bool,
}

struct WorkingState {
    vault_path: PathBuf,
    session_password: Option<Zeroizing<String>>,
    upgrade_banner_dismissed: bool,
    view: UnlockedView,
}

impl SekretsApp {
    pub fn new() -> (Self, Task<Message>) {
        (
            SekretsApp {
                screen: Some(Screen::Locating),
                ..Default::default()
            },
            run_blocking(Vault::locate, Message::Located),
        )
    }

    pub fn title(&self) -> String {
        "Sekrets".to_string()
    }

    pub fn theme(&self) -> iced::Theme {
        style::theme_for(self.theme_mode)
    }

    pub fn is_vault_session_active(&self) -> bool {
        matches!(
            &self.screen,
            Some(Screen::Unlocked { .. })
                | Some(Screen::MigrationPrompt { .. })
                | Some(Screen::Migrating { .. })
                | Some(Screen::Working { .. })
        )
    }

    pub fn tick_interval(&self) -> Option<Duration> {
        let fast = self.clipboard_copied_at.is_some()
            || self.toast.is_some()
            || matches!(
                &self.screen,
                Some(Screen::Unlocked {
                    view: UnlockedView::Browse {
                        copied_feedback: Some(_),
                        ..
                    },
                    ..
                })
            );
        if fast {
            Some(Duration::from_secs(1))
        } else if self.is_vault_session_active() {
            Some(Duration::from_secs(5))
        } else {
            None
        }
    }

    pub fn subscription(&self) -> iced::Subscription<Message> {
        let keyboard_sub = iced::event::listen_with(handle_keyboard_event);
        let tick_sub = match self.tick_interval() {
            Some(interval) => iced::time::every(interval).map(|_| Message::Tick),
            None => iced::Subscription::none(),
        };
        iced::Subscription::batch([keyboard_sub, tick_sub])
    }

    fn set_toast(&mut self, message: impl Into<String>) {
        self.toast = Some((message.into(), Instant::now()));
    }

    fn take_unlocked(&mut self) -> Option<UnlockedState> {
        match self.screen.take() {
            Some(Screen::Unlocked {
                vault,
                vault_path,
                session_password,
                view,
                last_activity,
                upgrade_banner_dismissed,
            }) => Some(UnlockedState {
                vault,
                vault_path,
                session_password,
                view,
                last_activity,
                upgrade_banner_dismissed,
            }),
            other => {
                self.screen = other;
                None
            }
        }
    }

    fn begin_working(&mut self, state: UnlockedState, op: WorkingKind) -> Vault {
        self.screen = Some(Screen::Working {
            vault_path: state.vault_path,
            session_password: state.session_password,
            last_activity: state.last_activity,
            upgrade_banner_dismissed: state.upgrade_banner_dismissed,
            op,
            view: Box::new(state.view),
        });
        state.vault
    }

    fn take_working(&mut self, expected_op: WorkingKind) -> Option<WorkingState> {
        match self.screen.take() {
            Some(Screen::Working {
                vault_path,
                session_password,
                upgrade_banner_dismissed,
                op,
                view,
                ..
            }) if op == expected_op => Some(WorkingState {
                vault_path,
                session_password,
                upgrade_banner_dismissed,
                view: *view,
            }),
            other => {
                // App locked while async work was in flight: preserve current screen & drop vault.
                self.screen = other;
                None
            }
        }
    }

    fn active_vault_path(&self) -> Option<PathBuf> {
        match &self.screen {
            Some(Screen::Unlocked { vault_path, .. })
            | Some(Screen::MigrationPrompt { vault_path, .. })
            | Some(Screen::Migrating { vault_path, .. })
            | Some(Screen::Working { vault_path, .. }) => Some(vault_path.clone()),
            _ => None,
        }
    }

    fn lock_active_session(&mut self, notice: String) -> Task<Message> {
        let Some(path) = self.active_vault_path() else {
            return Task::none();
        };
        // Replacing `self.screen` drops `Vault`, `session_password`, and form secrets (`Zeroizing`).
        // `self.clipboard_copied_at` stays intact on `SekretsApp` so clipboard clearing still fires.
        self.screen = Some(locked_screen(path, Some(notice)));
        text_input::focus(views::locked_password_id())
    }

    fn copy_secret_to_clipboard(
        &mut self,
        secret: String,
        target: CopyFeedbackTarget,
    ) -> Task<Message> {
        let now = Instant::now();
        self.clipboard_copied_at = Some((now, Zeroizing::new(secret.clone())));
        if let Some(Screen::Unlocked {
            view: UnlockedView::Browse {
                copied_feedback, ..
            },
            ..
        }) = &mut self.screen
        {
            *copied_feedback = Some((target, now));
        }
        self.set_toast(format!(
            "Password copied — clipboard clears in {}s",
            CLIPBOARD_CLEAR_DELAY.as_secs()
        ));
        iced::clipboard::write(secret)
    }

    fn cancel_current_subview(&mut self) -> Task<Message> {
        let screen = self.screen.take();
        match screen {
            Some(Screen::Unlocked {
                vault,
                vault_path,
                session_password,
                view,
                last_activity,
                upgrade_banner_dismissed,
            }) => {
                let next_view = match view {
                    UnlockedView::Edit {
                        return_query,
                        return_filter,
                        return_selected,
                        ..
                    }
                    | UnlockedView::ChangeMasterPassword {
                        return_query,
                        return_filter,
                        return_selected,
                        ..
                    }
                    | UnlockedView::Versions {
                        return_query,
                        return_filter,
                        return_selected,
                        ..
                    }
                    | UnlockedView::Import {
                        return_query,
                        return_filter,
                        return_selected,
                        ..
                    } => browse_view(return_query, return_filter, return_selected),
                    UnlockedView::DeleteConfirm {
                        key,
                        return_query,
                        return_filter,
                        ..
                    } => browse_view(return_query, return_filter, Some(key)),
                    other @ UnlockedView::Browse { .. } => other,
                };
                self.screen = Some(Screen::Unlocked {
                    vault,
                    vault_path,
                    session_password,
                    view: next_view,
                    last_activity,
                    upgrade_banner_dismissed,
                });
                Task::none()
            }
            Some(Screen::ImportBeforeUnlock {
                return_to_existing_vault,
                vault_path,
                importing: false,
                ..
            }) => {
                if return_to_existing_vault {
                    self.screen = Some(locked_screen(vault_path, None));
                    text_input::focus(views::locked_password_id())
                } else {
                    self.screen = Some(Screen::NoVaultFound {
                        path: vault_path,
                        password: Zeroizing::new(String::new()),
                        confirm: Zeroizing::new(String::new()),
                        show_password: false,
                        show_confirm: false,
                        error: None,
                        creating: false,
                    });
                    text_input::focus(views::create_password_id())
                }
            }
            other => {
                self.screen = other;
                Task::none()
            }
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        if !matches!(
            message,
            Message::Tick | Message::ClipboardCheckedForClear { .. }
        ) {
            match &mut self.screen {
                Some(Screen::Unlocked { last_activity, .. })
                | Some(Screen::MigrationPrompt { last_activity, .. })
                | Some(Screen::Migrating { last_activity, .. })
                | Some(Screen::Working { last_activity, .. }) => *last_activity = Instant::now(),
                _ => {}
            }
        }

        match message {
            Message::Located(Some(path)) => {
                self.screen = Some(locked_screen(path, None));
                text_input::focus(views::locked_password_id())
            }
            Message::Located(None) => {
                self.screen = Some(Screen::NoVaultFound {
                    path: default_vault_path(),
                    password: Zeroizing::new(String::new()),
                    confirm: Zeroizing::new(String::new()),
                    show_password: false,
                    show_confirm: false,
                    error: None,
                    creating: false,
                });
                text_input::focus(views::create_password_id())
            }
            Message::PasswordChanged(new_password) => {
                if let Some(Screen::Locked {
                    password,
                    error,
                    unlocking,
                    ..
                }) = &mut self.screen
                {
                    if !*unlocking {
                        *password = Zeroizing::new(new_password);
                        *error = None;
                    }
                }
                Task::none()
            }
            Message::ToggleLockShowPassword => {
                if let Some(Screen::Locked { show_password, .. }) = &mut self.screen {
                    *show_password = !*show_password;
                }
                Task::none()
            }
            Message::UnlockSubmitted => {
                let password = match &mut self.screen {
                    Some(Screen::Locked {
                        password,
                        error,
                        unlocking,
                        ..
                    }) => {
                        if *unlocking {
                            return Task::none();
                        }
                        *error = None;
                        *unlocking = true;
                        password.to_string()
                    }
                    _ => return Task::none(),
                };
                run_blocking(move || Vault::unlock(&password), Message::UnlockCompleted)
            }
            Message::UnlockCompleted(Ok(vault)) => {
                let (vault_path, session_password) = match self.screen.take() {
                    Some(Screen::Locked { path, password, .. }) => (path, Some(password)),
                    other => {
                        self.screen = other;
                        (default_vault_path(), None)
                    }
                };
                self.screen = Some(enter_unlocked_or_migration(
                    vault,
                    vault_path,
                    session_password,
                ));
                Task::none()
            }
            Message::UnlockCompleted(Err(err)) => {
                if let Some(Screen::Locked {
                    error, unlocking, ..
                }) = &mut self.screen
                {
                    *error = Some(err);
                    *unlocking = false;
                }
                text_input::focus(views::locked_password_id())
            }
            Message::CreatePasswordChanged(new_password) => {
                if let Some(Screen::NoVaultFound {
                    password,
                    error,
                    creating,
                    ..
                }) = &mut self.screen
                {
                    if !*creating {
                        *password = Zeroizing::new(new_password);
                        *error = None;
                    }
                }
                Task::none()
            }
            Message::CreateConfirmChanged(new_confirm) => {
                if let Some(Screen::NoVaultFound {
                    confirm,
                    error,
                    creating,
                    ..
                }) = &mut self.screen
                {
                    if !*creating {
                        *confirm = Zeroizing::new(new_confirm);
                        *error = None;
                    }
                }
                Task::none()
            }
            Message::ToggleCreateShowPassword => {
                if let Some(Screen::NoVaultFound { show_password, .. }) = &mut self.screen {
                    *show_password = !*show_password;
                }
                Task::none()
            }
            Message::ToggleCreateShowConfirm => {
                if let Some(Screen::NoVaultFound { show_confirm, .. }) = &mut self.screen {
                    *show_confirm = !*show_confirm;
                }
                Task::none()
            }
            Message::CreateFocusConfirm => text_input::focus(views::create_confirm_id()),
            Message::CreateSubmitted => {
                let password = match &mut self.screen {
                    Some(Screen::NoVaultFound {
                        password,
                        confirm,
                        error,
                        creating,
                        ..
                    }) => {
                        if *creating {
                            return Task::none();
                        }
                        if password.is_empty() {
                            *error = Some("Master password cannot be empty.".to_string());
                            return Task::none();
                        }
                        if *password != *confirm {
                            *error = Some("Passwords don't match.".to_string());
                            return Task::none();
                        }
                        *error = None;
                        *creating = true;
                        password.to_string()
                    }
                    _ => return Task::none(),
                };
                run_blocking(move || Vault::create(&password), Message::CreateCompleted)
            }
            Message::CreateCompleted(Ok(vault)) => {
                let (vault_path, session_password) = match self.screen.take() {
                    Some(Screen::NoVaultFound {
                        path,
                        password,
                        mut confirm,
                        ..
                    }) => {
                        confirm.zeroize();
                        (path, Some(password))
                    }
                    other => {
                        self.screen = other;
                        (default_vault_path(), None)
                    }
                };
                self.screen = Some(enter_unlocked_or_migration(
                    vault,
                    vault_path,
                    session_password,
                ));
                self.set_toast("Vault created with Quantum-Hardened v2 encryption");
                Task::none()
            }
            Message::CreateCompleted(Err(err)) => {
                if let Some(Screen::NoVaultFound {
                    error, creating, ..
                }) = &mut self.screen
                {
                    *error = Some(err.to_string());
                    *creating = false;
                }
                Task::none()
            }
            Message::MigrateAccepted => {
                let (vault, vault_path, session_password) = match self.screen.take() {
                    Some(Screen::MigrationPrompt {
                        vault,
                        vault_path,
                        session_password,
                        ..
                    }) => (vault, vault_path, session_password),
                    other => {
                        self.screen = other;
                        return Task::none();
                    }
                };
                self.screen = Some(Screen::Migrating {
                    vault_path,
                    session_password,
                    last_activity: Instant::now(),
                });
                run_blocking(
                    move || {
                        let mut v = vault;
                        let res = v.migrate();
                        (v, res)
                    },
                    |(v, res)| Message::MigrateCompleted(v, res),
                )
            }
            Message::MigrateDeclined => {
                match self.screen.take() {
                    Some(Screen::MigrationPrompt {
                        vault,
                        vault_path,
                        session_password,
                        ..
                    }) => {
                        self.screen = Some(unlocked_browse(
                            vault,
                            vault_path,
                            session_password,
                            false,
                            None,
                        ));
                    }
                    other => self.screen = other,
                }
                Task::none()
            }
            Message::MigrateCompleted(vault, result) => {
                let (vault_path, session_password) = match self.screen.take() {
                    Some(Screen::Migrating {
                        vault_path,
                        session_password,
                        ..
                    }) => (vault_path, session_password),
                    other => {
                        // App locked while migration was in flight: drop `vault`.
                        self.screen = other;
                        return Task::none();
                    }
                };
                self.screen = Some(unlocked_browse(
                    vault,
                    vault_path,
                    session_password,
                    false,
                    None,
                ));
                match result {
                    Ok(()) => self.set_toast("Vault upgraded to Quantum-Hardened v2"),
                    Err(e) => self.set_toast(format!("Upgrade deferred: {e}")),
                }
                Task::none()
            }
            Message::UpgradeToV2Requested => {
                let Some(state) = self.take_unlocked() else {
                    return Task::none();
                };
                let vault = self.begin_working(state, WorkingKind::UpgradingToV2);
                run_blocking(
                    move || {
                        let mut v = vault;
                        let res = v.upgrade_to_v2();
                        (v, res)
                    },
                    |(v, res)| Message::UpgradeToV2Completed(v, res),
                )
            }
            Message::UpgradeToV2Completed(vault, result) => {
                let Some(ctx) = self.take_working(WorkingKind::UpgradingToV2) else {
                    return Task::none();
                };
                self.screen = Some(Screen::Unlocked {
                    vault,
                    vault_path: ctx.vault_path,
                    session_password: ctx.session_password,
                    view: ctx.view,
                    last_activity: Instant::now(),
                    upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                });
                match result {
                    Ok(Some(slot)) => self.set_toast(format!(
                        "Upgraded to Quantum-Hardened v2 (backup saved as v{slot})"
                    )),
                    Ok(None) => self.set_toast("Upgraded to Quantum-Hardened v2"),
                    Err(err) => self.set_toast(format!("Upgrade failed: {err}")),
                }
                Task::none()
            }
            Message::DismissUpgradeBanner => {
                if let Some(Screen::Unlocked {
                    upgrade_banner_dismissed,
                    ..
                }) = &mut self.screen
                {
                    *upgrade_banner_dismissed = true;
                }
                Task::none()
            }
            Message::ToggleTheme => {
                self.theme_mode = self.theme_mode.toggle();
                Task::none()
            }
            Message::LockNow => self.lock_active_session("Vault locked.".to_string()),
            Message::SearchChanged(new_query) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Browse { query, .. },
                    ..
                }) = &mut self.screen
                {
                    *query = new_query;
                }
                Task::none()
            }
            Message::HealthFilterChanged(new_filter) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Browse { filter, .. },
                    ..
                }) = &mut self.screen
                {
                    *filter = new_filter;
                }
                Task::none()
            }
            Message::ResetFilters => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Browse { query, filter, .. },
                    ..
                }) = &mut self.screen
                {
                    query.clear();
                    *filter = HealthFilter::All;
                }
                Task::none()
            }
            Message::CredentialSelected(account, username) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Browse {
                            selected,
                            revealed,
                            history_revealed,
                            copied_feedback,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *selected = Some((account, username));
                    *revealed = false;
                    history_revealed.clear();
                    *copied_feedback = None;
                }
                Task::none()
            }
            Message::RevealToggled => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Browse { revealed, .. },
                    ..
                }) = &mut self.screen
                {
                    *revealed = !*revealed;
                }
                Task::none()
            }
            Message::HistoryRevealToggled(idx) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Browse {
                            history_revealed, ..
                        },
                    ..
                }) = &mut self.screen
                {
                    if !history_revealed.remove(&idx) {
                        history_revealed.insert(idx);
                    }
                }
                Task::none()
            }
            Message::CopyPassword(password) => {
                self.copy_secret_to_clipboard(password, CopyFeedbackTarget::Password)
            }
            Message::CopyHistoryPassword(idx, password) => {
                self.copy_secret_to_clipboard(password, CopyFeedbackTarget::History(idx))
            }
            Message::CopyUsername(username) => {
                self.clipboard_copied_at = None;
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Browse {
                            copied_feedback, ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *copied_feedback = Some((CopyFeedbackTarget::Username, Instant::now()));
                }
                self.set_toast("Username copied to clipboard");
                iced::clipboard::write(username)
            }
            Message::ClearClipboardNow => {
                self.clipboard_copied_at = None;
                self.set_toast("Clipboard cleared");
                iced::clipboard::write(String::new())
            }
            Message::NavigateToBrowse => self.cancel_current_subview(),
            Message::NavigateToAdd => {
                if let Some(Screen::Unlocked { view, .. }) = &mut self.screen {
                    let (return_query, return_filter, return_selected) = match view {
                        UnlockedView::Browse {
                            query,
                            filter,
                            selected,
                            ..
                        } => (query.clone(), *filter, selected.clone()),
                        _ => (String::new(), HealthFilter::All, None),
                    };
                    *view = UnlockedView::Edit {
                        key: None,
                        account: String::new(),
                        username: String::new(),
                        password: Zeroizing::new(String::new()),
                        show_password: false,
                        generator: GeneratorOptions::default(),
                        return_query,
                        return_filter,
                        return_selected,
                        error: None,
                    };
                    return text_input::focus(views::edit_account_id());
                }
                Task::none()
            }
            Message::NavigateToEdit(account, username) => {
                if let Some(Screen::Unlocked { vault, view, .. }) = &mut self.screen {
                    let (return_query, return_filter, return_selected) = match view {
                        UnlockedView::Browse {
                            query,
                            filter,
                            selected,
                            ..
                        } => (query.clone(), *filter, selected.clone()),
                        _ => (
                            String::new(),
                            HealthFilter::All,
                            Some((account.clone(), username.clone())),
                        ),
                    };
                    if let Some(cred) = vault.get(&account, &username) {
                        *view = UnlockedView::Edit {
                            key: Some((account.clone(), username.clone())),
                            account,
                            username,
                            password: Zeroizing::new(cred.password.clone()),
                            show_password: false,
                            generator: GeneratorOptions::default(),
                            return_query,
                            return_filter,
                            return_selected,
                            error: None,
                        };
                        return text_input::focus(views::edit_account_id());
                    }
                }
                Task::none()
            }
            Message::EditAccountChanged(v) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Edit { account, error, .. },
                    ..
                }) = &mut self.screen
                {
                    *account = v;
                    *error = None;
                }
                Task::none()
            }
            Message::EditUsernameChanged(v) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Edit {
                            username, error, ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *username = v;
                    *error = None;
                }
                Task::none()
            }
            Message::EditPasswordChanged(v) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Edit {
                            password, error, ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *password = Zeroizing::new(v);
                    *error = None;
                }
                Task::none()
            }
            Message::ToggleEditShowPassword => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Edit { show_password, .. },
                    ..
                }) = &mut self.screen
                {
                    *show_password = !*show_password;
                }
                Task::none()
            }
            Message::GeneratorLengthChanged(len) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Edit { generator, .. },
                    ..
                }) = &mut self.screen
                {
                    generator.length = len.clamp(12, 64);
                }
                Task::none()
            }
            Message::GeneratorUpperToggled(v) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Edit { generator, .. },
                    ..
                }) = &mut self.screen
                {
                    generator.upper = v;
                }
                Task::none()
            }
            Message::GeneratorLowerToggled(v) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Edit { generator, .. },
                    ..
                }) = &mut self.screen
                {
                    generator.lower = v;
                }
                Task::none()
            }
            Message::GeneratorDigitsToggled(v) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Edit { generator, .. },
                    ..
                }) = &mut self.screen
                {
                    generator.digits = v;
                }
                Task::none()
            }
            Message::GeneratorSymbolsToggled(v) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Edit { generator, .. },
                    ..
                }) = &mut self.screen
                {
                    generator.symbols = v;
                }
                Task::none()
            }
            Message::GeneratePassword => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Edit {
                            password,
                            show_password,
                            generator,
                            error,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *password =
                        Zeroizing::new(PasswordGenerator::generate_with_options(*generator));
                    *show_password = true;
                    *error = None;
                }
                Task::none()
            }
            Message::EditSubmitted => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Edit {
                            account,
                            username,
                            password,
                            error,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    if account.trim().is_empty() {
                        *error = Some(VaultError::Validation(
                            "Account name cannot be empty.".to_string(),
                        ));
                        return Task::none();
                    }
                    if username.trim().is_empty() {
                        *error = Some(VaultError::Validation(
                            "Username cannot be empty.".to_string(),
                        ));
                        return Task::none();
                    }
                    if password.is_empty() {
                        *error = Some(VaultError::Validation(
                            "Password cannot be empty.".to_string(),
                        ));
                        return Task::none();
                    }
                } else {
                    return Task::none();
                }

                let Some(state) = self.take_unlocked() else {
                    return Task::none();
                };
                let (existing_key, acc, user, pw) = match &state.view {
                    UnlockedView::Edit {
                        key,
                        account,
                        username,
                        password,
                        ..
                    } => (
                        key.clone(),
                        account.clone(),
                        username.clone(),
                        password.clone(),
                    ),
                    _ => unreachable!(),
                };
                let vault = self.begin_working(state, WorkingKind::SavingCredential);

                run_blocking(
                    move || {
                        let mut v = vault;
                        let res = match existing_key {
                            None => v.add(&acc, &user, &pw),
                            Some((old_acc, old_user)) => {
                                v.rename_or_update(&old_acc, &old_user, &acc, &user, &pw)
                            }
                        };
                        (v, res.map(|()| (acc, user)))
                    },
                    |(v, res)| Message::EditCompleted(v, res),
                )
            }
            Message::EditCompleted(vault, result) => {
                let Some(mut ctx) = self.take_working(WorkingKind::SavingCredential) else {
                    return Task::none();
                };
                match result {
                    Ok(saved_key) => {
                        let (is_edit, return_query, return_filter) = match &ctx.view {
                            UnlockedView::Edit {
                                key,
                                return_query,
                                return_filter,
                                ..
                            } => (key.is_some(), return_query.clone(), *return_filter),
                            _ => (false, String::new(), HealthFilter::All),
                        };
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: ctx.session_password,
                            view: browse_view(return_query, return_filter, Some(saved_key)),
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                        self.set_toast(if is_edit {
                            "Credential updated"
                        } else {
                            "Credential added"
                        });
                    }
                    Err(err) => {
                        if let UnlockedView::Edit { error, .. } = &mut ctx.view {
                            *error = Some(err);
                        }
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: ctx.session_password,
                            view: ctx.view,
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                    }
                }
                Task::none()
            }
            Message::DeleteRequested(account, username) => {
                if let Some(Screen::Unlocked { view, .. }) = &mut self.screen {
                    let (return_query, return_filter) = match view {
                        UnlockedView::Browse { query, filter, .. } => (query.clone(), *filter),
                        _ => (String::new(), HealthFilter::All),
                    };
                    *view = UnlockedView::DeleteConfirm {
                        key: (account, username),
                        return_query,
                        return_filter,
                        error: None,
                    };
                }
                Task::none()
            }
            Message::DeleteConfirmed => {
                let Some(state) = self.take_unlocked() else {
                    return Task::none();
                };
                let key = match &state.view {
                    UnlockedView::DeleteConfirm { key, .. } => key.clone(),
                    _ => {
                        self.screen = Some(Screen::Unlocked {
                            vault: state.vault,
                            vault_path: state.vault_path,
                            session_password: state.session_password,
                            view: state.view,
                            last_activity: state.last_activity,
                            upgrade_banner_dismissed: state.upgrade_banner_dismissed,
                        });
                        return Task::none();
                    }
                };
                let vault = self.begin_working(state, WorkingKind::DeletingCredential);
                run_blocking(
                    move || {
                        let mut v = vault;
                        let res = v.delete(&key.0, &key.1);
                        (v, res)
                    },
                    |(v, res)| Message::DeleteCompleted(v, res),
                )
            }
            Message::DeleteCompleted(vault, result) => {
                let Some(mut ctx) = self.take_working(WorkingKind::DeletingCredential) else {
                    return Task::none();
                };
                match result {
                    Ok(()) => {
                        let (return_query, return_filter) = match &ctx.view {
                            UnlockedView::DeleteConfirm {
                                return_query,
                                return_filter,
                                ..
                            } => (return_query.clone(), *return_filter),
                            _ => (String::new(), HealthFilter::All),
                        };
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: ctx.session_password,
                            view: browse_view(return_query, return_filter, None),
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                        self.set_toast("Credential deleted");
                    }
                    Err(err) => {
                        if let UnlockedView::DeleteConfirm { error, .. } = &mut ctx.view {
                            *error = Some(err);
                        }
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: ctx.session_password,
                            view: ctx.view,
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                    }
                }
                Task::none()
            }
            Message::DeleteCancelled => self.cancel_current_subview(),
            Message::NavigateToChangeMasterPassword => {
                if let Some(Screen::Unlocked { view, .. }) = &mut self.screen {
                    let (return_query, return_filter, return_selected) = match view {
                        UnlockedView::Browse {
                            query,
                            filter,
                            selected,
                            ..
                        } => (query.clone(), *filter, selected.clone()),
                        _ => (String::new(), HealthFilter::All, None),
                    };
                    *view = UnlockedView::ChangeMasterPassword {
                        new: Zeroizing::new(String::new()),
                        confirm: Zeroizing::new(String::new()),
                        show_new: false,
                        show_confirm: false,
                        return_query,
                        return_filter,
                        return_selected,
                        error: None,
                    };
                    return text_input::focus(views::change_mp_new_id());
                }
                Task::none()
            }
            Message::ChangeMpNewChanged(v) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::ChangeMasterPassword { new, error, .. },
                    ..
                }) = &mut self.screen
                {
                    *new = Zeroizing::new(v);
                    *error = None;
                }
                Task::none()
            }
            Message::ChangeMpConfirmChanged(v) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::ChangeMasterPassword { confirm, error, .. },
                    ..
                }) = &mut self.screen
                {
                    *confirm = Zeroizing::new(v);
                    *error = None;
                }
                Task::none()
            }
            Message::ToggleChangeMpShowNew => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::ChangeMasterPassword { show_new, .. },
                    ..
                }) = &mut self.screen
                {
                    *show_new = !*show_new;
                }
                Task::none()
            }
            Message::ToggleChangeMpShowConfirm => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::ChangeMasterPassword { show_confirm, .. },
                    ..
                }) = &mut self.screen
                {
                    *show_confirm = !*show_confirm;
                }
                Task::none()
            }
            Message::ChangeMpSubmitted => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::ChangeMasterPassword {
                            new,
                            confirm,
                            error,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    if new.is_empty() {
                        *error = Some(VaultError::Validation(
                            "New master password cannot be empty.".to_string(),
                        ));
                        return Task::none();
                    }
                    if *new != *confirm {
                        *error = Some(VaultError::Validation("Passwords don't match.".to_string()));
                        return Task::none();
                    }
                } else {
                    return Task::none();
                }

                let Some(state) = self.take_unlocked() else {
                    return Task::none();
                };
                let new_pw = match &state.view {
                    UnlockedView::ChangeMasterPassword { new, .. } => new.clone(),
                    _ => unreachable!(),
                };
                let vault = self.begin_working(state, WorkingKind::ChangingMasterPassword);
                run_blocking(
                    move || {
                        let mut v = vault;
                        let res = v.change_master_password(&new_pw);
                        (v, res)
                    },
                    |(v, res)| Message::ChangeMpCompleted(v, res),
                )
            }
            Message::ChangeMpCompleted(vault, result) => {
                let Some(mut ctx) = self.take_working(WorkingKind::ChangingMasterPassword) else {
                    return Task::none();
                };
                match result {
                    Ok(()) => {
                        let (new_pw, return_query, return_filter, return_selected) = match &ctx.view
                        {
                            UnlockedView::ChangeMasterPassword {
                                new,
                                return_query,
                                return_filter,
                                return_selected,
                                ..
                            } => (
                                Some(new.clone()),
                                return_query.clone(),
                                *return_filter,
                                return_selected.clone(),
                            ),
                            _ => (ctx.session_password, String::new(), HealthFilter::All, None),
                        };
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: new_pw,
                            view: browse_view(return_query, return_filter, return_selected),
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                        self.set_toast("Master password updated");
                    }
                    Err(err) => {
                        if let UnlockedView::ChangeMasterPassword { error, .. } = &mut ctx.view {
                            *error = Some(err);
                        }
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: ctx.session_password,
                            view: ctx.view,
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                    }
                }
                Task::none()
            }
            Message::NavigateToVersions => {
                if let Some(Screen::Unlocked { vault, view, .. }) = &mut self.screen {
                    let (return_query, return_filter, return_selected) = match view {
                        UnlockedView::Browse {
                            query,
                            filter,
                            selected,
                            ..
                        } => (query.clone(), *filter, selected.clone()),
                        _ => (String::new(), HealthFilter::All, None),
                    };
                    let (versions, error) = match vault.list_versions() {
                        Ok(v) => (v, None),
                        Err(e) => (Vec::new(), Some(e)),
                    };
                    *view = UnlockedView::Versions {
                        versions,
                        selected_version: None,
                        version_password: Zeroizing::new(String::new()),
                        show_password: false,
                        return_query,
                        return_filter,
                        return_selected,
                        error,
                    };
                }
                Task::none()
            }
            Message::VersionSelected(n) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Versions {
                            selected_version,
                            version_password,
                            error,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    if *selected_version != Some(n) {
                        *selected_version = Some(n);
                        *version_password = Zeroizing::new(String::new());
                        *error = None;
                    }
                    return text_input::focus(views::version_password_id());
                }
                Task::none()
            }
            Message::SwitchVersionPasswordChanged(v) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Versions {
                            version_password,
                            error,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *version_password = Zeroizing::new(v);
                    *error = None;
                }
                Task::none()
            }
            Message::ToggleVersionShowPassword => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Versions { show_password, .. },
                    ..
                }) = &mut self.screen
                {
                    *show_password = !*show_password;
                }
                Task::none()
            }
            Message::SwitchVersionRequested(n) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Versions {
                            selected_version,
                            version_password,
                            error,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *selected_version = Some(n);
                    if version_password.is_empty() {
                        *error = Some(VaultError::Validation(
                            "Enter the master password for this snapshot.".to_string(),
                        ));
                        return Task::none();
                    }
                } else {
                    return Task::none();
                }

                let Some(state) = self.take_unlocked() else {
                    return Task::none();
                };
                let pw = match &state.view {
                    UnlockedView::Versions {
                        version_password, ..
                    } => version_password.clone(),
                    _ => unreachable!(),
                };
                let vault = self.begin_working(state, WorkingKind::SwitchingVersion);
                run_blocking(
                    move || {
                        let mut v = vault;
                        let res = v.switch_version(n, &pw);
                        (v, res)
                    },
                    |(v, res)| Message::SwitchVersionCompleted(v, res),
                )
            }
            Message::SwitchVersionCompleted(vault, result) => {
                let Some(mut ctx) = self.take_working(WorkingKind::SwitchingVersion) else {
                    return Task::none();
                };
                match result {
                    Ok(()) => {
                        self.screen = Some(unlocked_browse(
                            vault,
                            ctx.vault_path,
                            ctx.session_password,
                            ctx.upgrade_banner_dismissed,
                            None,
                        ));
                        self.set_toast("Restored vault from snapshot");
                    }
                    Err(err) => {
                        if let UnlockedView::Versions { error, .. } = &mut ctx.view {
                            *error = Some(err);
                        }
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: ctx.session_password,
                            view: ctx.view,
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                    }
                }
                Task::none()
            }
            Message::NavigateToImportBeforeUnlock => {
                let prev = self.screen.take();
                let (return_to_existing_vault, vault_path) = match prev {
                    Some(Screen::Locked { path, .. }) => (true, path),
                    Some(Screen::NoVaultFound { path, .. }) => (false, path),
                    other => {
                        self.screen = other;
                        return Task::none();
                    }
                };
                self.screen = Some(Screen::ImportBeforeUnlock {
                    return_to_existing_vault,
                    vault_path,
                    source_path: String::new(),
                    password: Zeroizing::new(String::new()),
                    show_password: false,
                    error: None,
                    importing: false,
                });
                Task::none()
            }
            Message::NavigateToImport => {
                if let Some(Screen::Unlocked {
                    view,
                    session_password,
                    ..
                }) = &mut self.screen
                {
                    let (return_query, return_filter, return_selected) = match view {
                        UnlockedView::Browse {
                            query,
                            filter,
                            selected,
                            ..
                        } => (query.clone(), *filter, selected.clone()),
                        _ => (String::new(), HealthFilter::All, None),
                    };
                    *view = UnlockedView::Import {
                        source_path: String::new(),
                        password: Zeroizing::new(String::new()),
                        show_password: false,
                        use_current_password: session_password.is_some(),
                        mode: ImportMode::Merge,
                        return_query,
                        return_filter,
                        return_selected,
                        error: None,
                    };
                }
                Task::none()
            }
            Message::ImportBrowseClicked => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("Sekrets Vault", &["enc"])
                        .pick_file()
                        .await
                        .map(|handle| handle.path().to_path_buf())
                },
                Message::ImportFilePicked,
            ),
            Message::ImportFilePicked(Some(picked)) => {
                let picked_str = picked.display().to_string();
                match &mut self.screen {
                    Some(Screen::ImportBeforeUnlock {
                        source_path, error, ..
                    }) => {
                        *source_path = picked_str;
                        *error = None;
                        return text_input::focus(views::import_password_id());
                    }
                    Some(Screen::Unlocked {
                        view:
                            UnlockedView::Import {
                                source_path,
                                use_current_password,
                                error,
                                ..
                            },
                        session_password,
                        ..
                    }) => {
                        *source_path = picked_str;
                        *error = None;
                        if !(*use_current_password && session_password.is_some()) {
                            return text_input::focus(views::import_password_id());
                        }
                    }
                    _ => {}
                }
                Task::none()
            }
            Message::ImportFilePicked(None) => Task::none(),
            Message::ImportPathChanged(p) => {
                match &mut self.screen {
                    Some(Screen::ImportBeforeUnlock {
                        source_path,
                        error,
                        importing,
                        ..
                    }) if !*importing => {
                        *source_path = p;
                        *error = None;
                    }
                    Some(Screen::Unlocked {
                        view:
                            UnlockedView::Import {
                                source_path, error, ..
                            },
                        ..
                    }) => {
                        *source_path = p;
                        *error = None;
                    }
                    _ => {}
                }
                Task::none()
            }
            Message::ImportPasswordChanged(pw) => {
                match &mut self.screen {
                    Some(Screen::ImportBeforeUnlock {
                        password,
                        error,
                        importing,
                        ..
                    }) if !*importing => {
                        *password = Zeroizing::new(pw);
                        *error = None;
                    }
                    Some(Screen::Unlocked {
                        view:
                            UnlockedView::Import {
                                password, error, ..
                            },
                        ..
                    }) => {
                        *password = Zeroizing::new(pw);
                        *error = None;
                    }
                    _ => {}
                }
                Task::none()
            }
            Message::ToggleImportShowPassword => {
                match &mut self.screen {
                    Some(Screen::ImportBeforeUnlock { show_password, .. }) => {
                        *show_password = !*show_password;
                    }
                    Some(Screen::Unlocked {
                        view: UnlockedView::Import { show_password, .. },
                        ..
                    }) => {
                        *show_password = !*show_password;
                    }
                    _ => {}
                }
                Task::none()
            }
            Message::ImportUseCurrentPasswordToggled(use_current) => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Import {
                            use_current_password,
                            password,
                            error,
                            ..
                        },
                    ..
                }) = &mut self.screen
                {
                    *use_current_password = use_current;
                    *error = None;
                    if use_current {
                        *password = Zeroizing::new(String::new());
                    }
                }
                Task::none()
            }
            Message::ImportModeSelected(selected_mode) => {
                if let Some(Screen::Unlocked {
                    view: UnlockedView::Import { mode, .. },
                    ..
                }) = &mut self.screen
                {
                    *mode = selected_mode;
                }
                Task::none()
            }
            Message::ImportSubmitted => match &mut self.screen {
                Some(Screen::ImportBeforeUnlock {
                    vault_path,
                    source_path,
                    password,
                    error,
                    importing,
                    ..
                }) => {
                    if *importing {
                        return Task::none();
                    }
                    let trimmed = source_path.trim().to_string();
                    if trimmed.is_empty() {
                        *error = Some("Select or enter the path to an .enc file.".to_string());
                        return Task::none();
                    }
                    if password.is_empty() {
                        *error = Some("Enter the master password for this .enc file.".to_string());
                        return Task::none();
                    }
                    *error = None;
                    *importing = true;
                    let pw = password.clone();
                    let fallback = vault_path.clone();
                    run_blocking(
                        move || {
                            Vault::import_as_new_vault(Path::new(&trimmed), &pw)
                                .map(|(v, s)| (v, s, Vault::locate().unwrap_or(fallback)))
                        },
                        Message::ImportBeforeUnlockCompleted,
                    )
                }
                Some(Screen::Unlocked {
                    view:
                        UnlockedView::Import {
                            source_path,
                            password,
                            use_current_password,
                            error,
                            ..
                        },
                    session_password,
                    ..
                }) => {
                    let trimmed = source_path.trim().to_string();
                    if trimmed.is_empty() {
                        *error = Some("Select or enter the path to an .enc file.".to_string());
                        return Task::none();
                    }
                    let effective_pw = if *use_current_password {
                        match session_password {
                            Some(sp) => sp.clone(),
                            None => password.clone(),
                        }
                    } else {
                        password.clone()
                    };
                    if effective_pw.is_empty() {
                        *error = Some("Enter the master password for this .enc file.".to_string());
                        return Task::none();
                    }

                    let Some(state) = self.take_unlocked() else {
                        return Task::none();
                    };

                    let mode = match &state.view {
                        UnlockedView::Import { mode, .. } => *mode,
                        _ => ImportMode::Merge,
                    };

                    let vault = self.begin_working(state, WorkingKind::ImportingVault);

                    run_blocking(
                        move || {
                            let mut v = vault;
                            let res = v.import_file(Path::new(&trimmed), &effective_pw, mode);
                            (v, res)
                        },
                        |(v, res)| Message::ImportUnlockedCompleted(v, res),
                    )
                }
                _ => Task::none(),
            },
            Message::ImportBeforeUnlockCompleted(Ok((vault, summary, vault_path))) => {
                let session_password = match self.screen.take() {
                    Some(Screen::ImportBeforeUnlock { password, .. }) => Some(password),
                    other => {
                        self.screen = other;
                        None
                    }
                };
                self.screen = Some(unlocked_browse(
                    vault,
                    vault_path,
                    session_password,
                    false,
                    None,
                ));
                self.set_toast(format_import_toast(&summary, None));
                Task::none()
            }
            Message::ImportBeforeUnlockCompleted(Err(err)) => {
                if let Some(Screen::ImportBeforeUnlock {
                    error, importing, ..
                }) = &mut self.screen
                {
                    *error = Some(err.to_string());
                    *importing = false;
                }
                Task::none()
            }
            Message::ImportUnlockedCompleted(vault, result) => {
                let Some(mut ctx) = self.take_working(WorkingKind::ImportingVault) else {
                    return Task::none();
                };
                match result {
                    Ok(summary) => {
                        let mode = match &ctx.view {
                            UnlockedView::Import { mode, .. } => *mode,
                            _ => ImportMode::Merge,
                        };
                        self.screen = Some(unlocked_browse(
                            vault,
                            ctx.vault_path,
                            ctx.session_password,
                            ctx.upgrade_banner_dismissed,
                            None,
                        ));
                        self.set_toast(format_import_toast(&summary, Some(mode)));
                    }
                    Err(err) => {
                        if let UnlockedView::Import { error, .. } = &mut ctx.view {
                            *error = Some(err.to_string());
                        }
                        self.screen = Some(Screen::Unlocked {
                            vault,
                            vault_path: ctx.vault_path,
                            session_password: ctx.session_password,
                            view: ctx.view,
                            last_activity: Instant::now(),
                            upgrade_banner_dismissed: ctx.upgrade_banner_dismissed,
                        });
                    }
                }
                Task::none()
            }
            Message::ImportCancelled => self.cancel_current_subview(),
            Message::ShortcutFocusSearch => {
                if matches!(
                    self.screen,
                    Some(Screen::Unlocked {
                        view: UnlockedView::Browse { .. },
                        ..
                    })
                ) {
                    return text_input::focus(views::search_input_id());
                }
                Task::none()
            }
            Message::ShortcutNewCredential => {
                if matches!(
                    self.screen,
                    Some(Screen::Unlocked {
                        view: UnlockedView::Browse { .. },
                        ..
                    })
                ) {
                    return self.update(Message::NavigateToAdd);
                }
                Task::none()
            }
            Message::EscapePressed => {
                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Browse {
                            query,
                            filter,
                            selected,
                            revealed,
                            history_revealed,
                            copied_feedback,
                        },
                    ..
                }) = &mut self.screen
                {
                    if !query.is_empty() {
                        query.clear();
                    } else if *filter != HealthFilter::All {
                        *filter = HealthFilter::All;
                    } else if selected.is_some() {
                        *selected = None;
                        *revealed = false;
                        history_revealed.clear();
                        *copied_feedback = None;
                    }
                    return Task::none();
                }
                self.cancel_current_subview()
            }
            Message::FocusCycle { reverse } => {
                if reverse {
                    iced::widget::focus_previous()
                } else {
                    iced::widget::focus_next()
                }
            }
            Message::SelectAdjacentCredential(delta) => {
                if let Some(Screen::Unlocked {
                    vault,
                    view:
                        UnlockedView::Browse {
                            query,
                            filter,
                            selected,
                            revealed,
                            history_revealed,
                            copied_feedback,
                        },
                    ..
                }) = &mut self.screen
                {
                    let health = vault.health_summary();
                    let list = views::workspace::filter_credentials(vault, query, *filter, &health);
                    if list.is_empty() {
                        return Task::none();
                    }
                    let next_idx = match selected {
                        None => {
                            if delta >= 0 {
                                0
                            } else {
                                list.len() - 1
                            }
                        }
                        Some((acc, user)) => {
                            let cur = list
                                .iter()
                                .position(|c| &c.account == acc && &c.username == user);
                            match cur {
                                Some(i) => {
                                    let len = list.len() as isize;
                                    (i as isize + delta).clamp(0, len - 1) as usize
                                }
                                None => 0,
                            }
                        }
                    };
                    let target = list[next_idx];
                    *selected = Some((target.account.clone(), target.username.clone()));
                    *revealed = false;
                    history_revealed.clear();
                    *copied_feedback = None;
                }
                Task::none()
            }
            Message::ClipboardCheckedForClear { expected, current } => {
                if current.as_deref() == Some(expected.as_str()) {
                    self.set_toast("Clipboard cleared");
                    return iced::clipboard::write(String::new());
                }
                Task::none()
            }
            Message::Tick => {
                let now = Instant::now();

                if let Some((_, created_at)) = &self.toast {
                    if now.duration_since(*created_at) >= TOAST_DURATION {
                        self.toast = None;
                    }
                }

                if let Some(Screen::Unlocked {
                    view:
                        UnlockedView::Browse {
                            copied_feedback, ..
                        },
                    ..
                }) = &mut self.screen
                {
                    if let Some((_, copied_at)) = copied_feedback {
                        if now.duration_since(*copied_at) >= COPY_FEEDBACK_DURATION {
                            *copied_feedback = None;
                        }
                    }
                }

                let lock_target = match &self.screen {
                    Some(Screen::Unlocked {
                        vault_path,
                        last_activity,
                        ..
                    })
                    | Some(Screen::MigrationPrompt {
                        vault_path,
                        last_activity,
                        ..
                    })
                    | Some(Screen::Migrating {
                        vault_path,
                        last_activity,
                        ..
                    })
                    | Some(Screen::Working {
                        vault_path,
                        last_activity,
                        ..
                    }) if should_lock(*last_activity, now, AUTO_LOCK_TIMEOUT) => {
                        Some(vault_path.clone())
                    }
                    _ => None,
                };

                if let Some(path) = lock_target {
                    self.screen = Some(locked_screen(
                        path,
                        Some("Vault auto-locked after 5 minutes of inactivity.".to_string()),
                    ));
                }

                let expected = match &self.clipboard_copied_at {
                    Some((copied_at, _))
                        if should_clear_clipboard(*copied_at, now, CLIPBOARD_CLEAR_DELAY) =>
                    {
                        self.clipboard_copied_at
                            .take()
                            .map(|(_, secret)| (*secret).clone())
                    }
                    _ => None,
                };

                match expected {
                    Some(expected) => iced::clipboard::read().map(move |current| {
                        Message::ClipboardCheckedForClear {
                            expected: expected.clone(),
                            current,
                        }
                    }),
                    None => Task::none(),
                }
            }
        }
    }

    fn view_unlocked_body<'a>(
        &'a self,
        view: &'a UnlockedView,
        vault: Option<&'a Vault>,
        session_password: Option<&'a Zeroizing<String>>,
        upgrade_banner_dismissed: bool,
        busy: bool,
    ) -> Element<'a, Message> {
        match view {
            UnlockedView::Browse {
                query,
                filter,
                selected,
                revealed,
                history_revealed,
                copied_feedback,
            } => match vault {
                Some(v) => views::workspace::view_workspace(
                    v,
                    query,
                    *filter,
                    selected.as_ref(),
                    *revealed,
                    history_revealed,
                    copied_feedback.map(|(target, _)| target),
                    upgrade_banner_dismissed,
                    self.theme_mode,
                ),
                None => views::centered_message("Upgrading vault to Quantum-Hardened v2…"),
            },
            UnlockedView::Edit {
                key,
                account,
                username,
                password,
                show_password,
                generator,
                error,
                ..
            } => views::forms::view_edit(
                key.as_ref(),
                account,
                username,
                password,
                *show_password,
                *generator,
                error.as_ref(),
                busy,
                self.theme_mode,
            ),
            UnlockedView::DeleteConfirm { key, error, .. } => {
                views::forms::view_delete_confirm(key, error.as_ref(), busy, self.theme_mode)
            }
            UnlockedView::ChangeMasterPassword {
                new,
                confirm,
                show_new,
                show_confirm,
                error,
                ..
            } => views::forms::view_change_master_password(
                new,
                confirm,
                *show_new,
                *show_confirm,
                error.as_ref(),
                busy,
                self.theme_mode,
            ),
            UnlockedView::Versions {
                versions,
                selected_version,
                version_password,
                show_password,
                error,
                ..
            } => views::versions::view_versions(
                versions,
                *selected_version,
                version_password,
                *show_password,
                error.as_ref(),
                busy,
                self.theme_mode,
            ),
            UnlockedView::Import {
                source_path,
                password,
                show_password,
                use_current_password,
                mode,
                error,
                ..
            } => views::import::view_import_unlocked(
                source_path,
                password,
                *show_password,
                *use_current_password,
                session_password.is_some(),
                *mode,
                error.as_deref(),
                busy,
                self.theme_mode,
            ),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let main_view: Element<'_, Message> = match &self.screen {
            Some(Screen::Locating) => views::centered_message("Looking for your sekrets file…"),
            Some(Screen::NoVaultFound {
                path,
                password,
                confirm,
                show_password,
                show_confirm,
                error,
                creating,
            }) => views::auth::view_no_vault_found(
                path,
                password,
                confirm,
                *show_password,
                *show_confirm,
                error.as_deref(),
                *creating,
                self.theme_mode,
            ),
            Some(Screen::Locked {
                path,
                password,
                show_password,
                error,
                notice,
                unlocking,
            }) => views::auth::view_locked(
                path,
                password,
                *show_password,
                error.as_ref(),
                notice.as_deref(),
                *unlocking,
                self.theme_mode,
            ),
            Some(Screen::ImportBeforeUnlock {
                return_to_existing_vault,
                source_path,
                password,
                show_password,
                error,
                importing,
                ..
            }) => views::import::view_import_before_unlock(
                *return_to_existing_vault,
                source_path,
                password,
                *show_password,
                error.as_deref(),
                *importing,
                self.theme_mode,
            ),
            Some(Screen::MigrationPrompt { vault_path, .. }) => {
                views::auth::view_migration_prompt(vault_path, self.theme_mode)
            }
            Some(Screen::Migrating { .. }) => {
                views::centered_message("Upgrading your vault to Quantum-Hardened v2…")
            }
            Some(Screen::Unlocked {
                vault,
                session_password,
                view,
                upgrade_banner_dismissed,
                ..
            }) => self.view_unlocked_body(
                view,
                Some(vault),
                session_password.as_ref(),
                *upgrade_banner_dismissed,
                false,
            ),
            Some(Screen::Working {
                session_password,
                upgrade_banner_dismissed,
                op,
                view,
                ..
            }) => {
                if *op == WorkingKind::UpgradingToV2 {
                    views::centered_message("Upgrading vault to Quantum-Hardened v2…")
                } else {
                    self.view_unlocked_body(
                        view,
                        None,
                        session_password.as_ref(),
                        *upgrade_banner_dismissed,
                        true,
                    )
                }
            }
            None => views::centered_message(""),
        };

        let remaining_secs = self.clipboard_copied_at.as_ref().map(|(copied_at, _)| {
            let elapsed = Instant::now().duration_since(*copied_at);
            CLIPBOARD_CLEAR_DELAY.saturating_sub(elapsed).as_secs()
        });
        let toast_text = self.toast.as_ref().map(|(msg, _)| msg.as_str());

        if let Some(bar) = views::status_bar(toast_text, remaining_secs) {
            column![
                iced::widget::container(main_view)
                    .width(Length::Fill)
                    .height(Length::Fill),
                bar,
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        } else {
            main_view
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;
    use iced_runtime::task::into_stream;
    use iced_runtime::Action;
    use sekrets_core::VaultFormat;

    const TEST_PASSWORD: &str = "hunter2-strong-test";

    struct TempTestDir(PathBuf);

    impl TempTestDir {
        fn new(label: &str) -> Self {
            static SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let id = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "sekrets_gui_{}_{}_{}",
                label,
                std::process::id(),
                id
            ));
            std::fs::create_dir_all(&path).expect("create temp dir");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn drive_task(task: Task<Message>) -> Vec<Message> {
        let Some(stream) = into_stream(task) else {
            return Vec::new();
        };
        futures::executor::block_on(
            stream
                .filter_map(|action| async move {
                    match action {
                        Action::Output(message) => Some(message),
                        _ => None,
                    }
                })
                .collect::<Vec<_>>(),
        )
    }

    fn first_action(task: Task<Message>) -> Option<Action<Message>> {
        let stream = into_stream(task)?;
        futures::executor::block_on(Box::pin(stream).next())
    }

    fn test_vault() -> Vault {
        Vault::create(TEST_PASSWORD)
            .or_else(|_| Vault::unlock(TEST_PASSWORD))
            .expect("vault should be available")
    }

    fn unlocked_with(view: UnlockedView) -> SekretsApp {
        let vault = test_vault();
        let vault_path = Vault::locate().unwrap_or_else(default_vault_path);
        SekretsApp {
            screen: Some(Screen::Unlocked {
                vault,
                vault_path,
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                view,
                last_activity: Instant::now(),
                upgrade_banner_dismissed: false,
            }),
            ..Default::default()
        }
    }

    fn unlocked_app_with_vault(vault: Vault) -> SekretsApp {
        let vault_path = Vault::locate().unwrap_or_else(default_vault_path);
        SekretsApp {
            screen: Some(Screen::Unlocked {
                vault,
                vault_path,
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                view: browse_view(String::new(), HealthFilter::All, None),
                last_activity: Instant::now(),
                upgrade_banner_dismissed: false,
            }),
            ..Default::default()
        }
    }

    fn assert_on_browse(app: &SekretsApp) {
        assert!(matches!(
            app.screen,
            Some(Screen::Unlocked {
                view: UnlockedView::Browse { .. },
                ..
            })
        ));
    }

    // ---------------------------------------------------------------------------------
    // Startup & Auth
    // ---------------------------------------------------------------------------------

    #[test]
    fn locating_transitions_to_locked_when_vault_found() {
        let mut app = SekretsApp {
            screen: Some(Screen::Locating),
            ..Default::default()
        };
        let _ = app.update(Message::Located(Some(PathBuf::from("/tmp/sekrets.enc"))));
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));
    }

    #[test]
    fn locating_transitions_to_no_vault_found_when_absent() {
        let mut app = SekretsApp {
            screen: Some(Screen::Locating),
            ..Default::default()
        };
        let _ = app.update(Message::Located(None));
        assert!(matches!(app.screen, Some(Screen::NoVaultFound { .. })));
    }

    #[test]
    fn password_input_updates_locked_screen_and_clears_stale_error() {
        let mut app = SekretsApp {
            screen: Some(Screen::Locked {
                path: PathBuf::from("/tmp/sekrets.enc"),
                password: Zeroizing::new(String::new()),
                show_password: false,
                error: Some(VaultError::WrongPassword),
                notice: None,
                unlocking: false,
            }),
            ..Default::default()
        };
        let _ = app.update(Message::PasswordChanged("hunter2".to_string()));
        match &app.screen {
            Some(Screen::Locked {
                password, error, ..
            }) => {
                assert_eq!(password.as_str(), "hunter2");
                assert!(error.is_none(), "typing must clear stale error");
            }
            _ => panic!("expected Locked screen"),
        }
    }

    #[test]
    fn unlock_double_submit_guard_ignores_second_submit_while_unlocking() {
        Vault::create(TEST_PASSWORD).expect("create should succeed");
        let mut app = SekretsApp {
            screen: Some(Screen::Locked {
                path: Vault::locate().expect("vault should exist"),
                password: Zeroizing::new(TEST_PASSWORD.to_string()),
                show_password: false,
                error: None,
                notice: None,
                unlocking: false,
            }),
            ..Default::default()
        };

        let task1 = app.update(Message::UnlockSubmitted);
        assert!(matches!(
            app.screen,
            Some(Screen::Locked {
                unlocking: true,
                ..
            })
        ));
        let task2 = app.update(Message::UnlockSubmitted);
        assert!(
            first_action(task2).is_none(),
            "double submit must be ignored"
        );

        // Typing while unlocking is also ignored so in-flight password remains exact.
        let _ = app.update(Message::PasswordChanged("tampered".to_string()));
        match &app.screen {
            Some(Screen::Locked { password, .. }) => assert_eq!(password.as_str(), TEST_PASSWORD),
            _ => panic!("expected Locked"),
        }

        for msg in drive_task(task1) {
            let _ = app.update(msg);
        }
        assert_on_browse(&app);
    }

    #[test]
    fn unlock_submitted_drives_the_task_to_a_real_unlock_completed_ok() {
        Vault::create(TEST_PASSWORD).expect("create should succeed");
        let mut app = SekretsApp {
            screen: Some(Screen::Locked {
                path: Vault::locate().expect("vault should exist"),
                password: Zeroizing::new(TEST_PASSWORD.to_string()),
                show_password: false,
                error: None,
                notice: None,
                unlocking: false,
            }),
            ..Default::default()
        };

        let messages = drive_task(app.update(Message::UnlockSubmitted));
        assert_eq!(messages.len(), 1);
        assert!(matches!(messages[0], Message::UnlockCompleted(Ok(_))));

        for message in messages {
            let _ = app.update(message);
        }
        assert_on_browse(&app);
        match &app.screen {
            Some(Screen::Unlocked {
                session_password, ..
            }) => {
                assert_eq!(
                    session_password.as_ref().map(|z| z.as_str()),
                    Some(TEST_PASSWORD)
                );
            }
            _ => panic!("expected Unlocked screen"),
        }
    }

    #[test]
    fn unlock_submitted_with_a_wrong_password_drives_to_a_real_error() {
        Vault::create(TEST_PASSWORD).expect("create should succeed");
        let mut app = SekretsApp {
            screen: Some(Screen::Locked {
                path: Vault::locate().expect("vault should exist"),
                password: Zeroizing::new("definitely-not-it".to_string()),
                show_password: false,
                error: None,
                notice: None,
                unlocking: false,
            }),
            ..Default::default()
        };

        let messages = drive_task(app.update(Message::UnlockSubmitted));
        assert_eq!(messages.len(), 1);
        assert!(matches!(
            messages[0],
            Message::UnlockCompleted(Err(VaultError::WrongPassword))
        ));
        for m in messages {
            let _ = app.update(m);
        }
        assert!(matches!(
            app.screen,
            Some(Screen::Locked {
                unlocking: false,
                error: Some(VaultError::WrongPassword),
                ..
            })
        ));
    }

    #[test]
    fn create_submitted_validation_and_double_submit_guard() {
        let mut app = SekretsApp {
            screen: Some(Screen::NoVaultFound {
                path: PathBuf::from("/tmp/sekrets.enc"),
                password: Zeroizing::new(String::new()),
                confirm: Zeroizing::new(String::new()),
                show_password: false,
                show_confirm: false,
                error: None,
                creating: false,
            }),
            ..Default::default()
        };
        let _ = app.update(Message::CreateSubmitted);
        assert!(matches!(
            app.screen,
            Some(Screen::NoVaultFound {
                error: Some(_),
                creating: false,
                ..
            })
        ));

        let _ = app.update(Message::CreatePasswordChanged("hunter2".to_string()));
        let _ = app.update(Message::CreateConfirmChanged("different".to_string()));
        let _ = app.update(Message::CreateSubmitted);
        assert!(matches!(
            app.screen,
            Some(Screen::NoVaultFound {
                error: Some(_),
                creating: false,
                ..
            })
        ));

        let _ = app.update(Message::CreateConfirmChanged("hunter2".to_string()));
        let task1 = app.update(Message::CreateSubmitted);
        assert!(matches!(
            app.screen,
            Some(Screen::NoVaultFound { creating: true, .. })
        ));
        let task2 = app.update(Message::CreateSubmitted);
        assert!(first_action(task2).is_none());

        let messages = drive_task(task1);
        assert!(matches!(messages[0], Message::CreateCompleted(Ok(_))));
        for m in messages {
            let _ = app.update(m);
        }
        assert_on_browse(&app);
    }

    // ---------------------------------------------------------------------------------
    // Migration & v1 -> v2 Upgrade
    // ---------------------------------------------------------------------------------

    #[test]
    fn unlock_completed_with_needs_migration_shows_migration_prompt() {
        sekrets_core::encryption::encryptor::encrypt_text(
            "github - username: foo, password: bar",
            TEST_PASSWORD,
        )
        .expect("encrypt_text should succeed");
        let vault = Vault::unlock(TEST_PASSWORD).expect("unlock should succeed");
        assert!(vault.needs_migration());

        let mut app = SekretsApp {
            screen: Some(Screen::Locked {
                path: Vault::locate().unwrap(),
                password: Zeroizing::new(TEST_PASSWORD.to_string()),
                show_password: false,
                error: None,
                notice: None,
                unlocking: true,
            }),
            ..Default::default()
        };
        let _ = app.update(Message::UnlockCompleted(Ok(vault)));
        assert!(matches!(app.screen, Some(Screen::MigrationPrompt { .. })));
    }

    #[test]
    fn migrate_declined_goes_to_unlocked_without_migrating() {
        sekrets_core::encryption::encryptor::encrypt_text(
            "github - username: foo, password: bar",
            TEST_PASSWORD,
        )
        .expect("encrypt_text should succeed");
        let vault = Vault::unlock(TEST_PASSWORD).expect("unlock should succeed");
        let mut app = SekretsApp {
            screen: Some(Screen::MigrationPrompt {
                vault,
                vault_path: Vault::locate().unwrap(),
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                last_activity: Instant::now(),
            }),
            ..Default::default()
        };

        let _ = app.update(Message::MigrateDeclined);
        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                upgrade_banner_dismissed,
                ..
            }) => {
                assert!(vault.needs_migration());
                assert!(!upgrade_banner_dismissed);
            }
            _ => panic!("expected Unlocked screen"),
        }
    }

    #[test]
    fn migrate_accepted_drives_task_and_handles_auto_lock_while_in_flight() {
        sekrets_core::encryption::encryptor::encrypt_text(
            "github - username: foo, password: bar",
            TEST_PASSWORD,
        )
        .expect("encrypt_text should succeed");
        let vault = Vault::unlock(TEST_PASSWORD).expect("unlock should succeed");

        let mut app = SekretsApp {
            screen: Some(Screen::MigrationPrompt {
                vault,
                vault_path: Vault::locate().unwrap(),
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                last_activity: Instant::now(),
            }),
            ..Default::default()
        };

        let messages = drive_task(app.update(Message::MigrateAccepted));
        assert!(matches!(app.screen, Some(Screen::Migrating { .. })));
        assert_eq!(messages.len(), 1);
        assert!(matches!(messages[0], Message::MigrateCompleted(_, Ok(()))));

        for m in messages {
            let _ = app.update(m);
        }
        match &app.screen {
            Some(Screen::Unlocked { vault, .. }) => assert!(!vault.needs_migration()),
            _ => panic!("expected Unlocked screen after migration"),
        }
    }

    #[test]
    fn tick_locks_during_migration_and_completion_does_not_reopen_vault() {
        let vault = test_vault();
        let path = Vault::locate().unwrap();
        let mut app = SekretsApp {
            screen: Some(Screen::Migrating {
                vault_path: path.clone(),
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                last_activity: Instant::now() - Duration::from_secs(301),
            }),
            ..Default::default()
        };
        let _ = app.update(Message::Tick);
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));

        let _ = app.update(Message::MigrateCompleted(vault, Ok(())));
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));
    }

    #[test]
    fn v1_vault_one_click_upgrade_to_v2_creates_backup_and_upgrades_format() {
        let path = get_encrypted_file_path(ENCRYPTED_FILENAME);
        sekrets_core::encryption::encryptor::encrypt_v1_for_test(
            "github - username: alice, password: secret",
            TEST_PASSWORD,
            &path,
        )
        .expect("v1 fixture should write");

        let vault = Vault::unlock(TEST_PASSWORD).expect("unlock v1 should succeed");
        assert_eq!(vault.format(), VaultFormat::V1LegacyAesGcm);
        assert!(vault.needs_crypto_upgrade());

        let mut app = SekretsApp {
            screen: Some(unlocked_browse(
                vault,
                path,
                Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                false,
                None,
            )),
            ..Default::default()
        };

        let messages = drive_task(app.update(Message::UpgradeToV2Requested));
        assert!(matches!(
            app.screen,
            Some(Screen::Working {
                op: WorkingKind::UpgradingToV2,
                ..
            })
        ));
        assert!(matches!(
            messages[0],
            Message::UpgradeToV2Completed(_, Ok(Some(_)))
        ));

        for m in messages {
            let _ = app.update(m);
        }
        match &app.screen {
            Some(Screen::Unlocked { vault, .. }) => {
                assert_eq!(vault.format(), VaultFormat::V2QuantumHardened);
                assert!(!vault.needs_crypto_upgrade());
                assert!(!vault.needs_migration());
                assert_eq!(vault.list_versions().unwrap().len(), 1);
            }
            _ => panic!("expected Unlocked screen after v2 upgrade"),
        }
    }

    #[test]
    fn dismiss_upgrade_banner_hides_banner_for_session() {
        let mut app = unlocked_with(browse_view(String::new(), HealthFilter::All, None));
        let _ = app.update(Message::DismissUpgradeBanner);
        match &app.screen {
            Some(Screen::Unlocked {
                upgrade_banner_dismissed,
                ..
            }) => assert!(*upgrade_banner_dismissed),
            _ => panic!("expected Unlocked"),
        }
    }

    // ---------------------------------------------------------------------------------
    // Workspace: Exact lookup, Health filters, History Reveal/Copy, Shortcuts, Theme
    // ---------------------------------------------------------------------------------

    #[test]
    fn exact_credential_lookup_with_prefix_collisions() {
        let mut vault = Vault::create(TEST_PASSWORD).expect("create should succeed");
        vault.add("github-enterprise", "alice", "ent-pw").unwrap();
        vault.add("github", "alice", "personal-pw").unwrap();
        vault.add("github", "bob", "bob-pw").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::CredentialSelected(
            "github".to_string(),
            "alice".to_string(),
        ));
        let _ = app.view();

        let _ = app.update(Message::NavigateToEdit(
            "github".to_string(),
            "alice".to_string(),
        ));
        match &app.screen {
            Some(Screen::Unlocked {
                view:
                    UnlockedView::Edit {
                        key,
                        account,
                        username,
                        password,
                        ..
                    },
                ..
            }) => {
                assert_eq!(key, &Some(("github".to_string(), "alice".to_string())));
                assert_eq!(account, "github");
                assert_eq!(username, "alice");
                assert_eq!(password.as_str(), "personal-pw");
            }
            _ => panic!("expected Edit view with exact credential"),
        }
    }

    #[test]
    fn health_filter_chips_filter_weak_reused_and_stale_credentials() {
        let dir = TempTestDir::new("health");
        let stale_ts = "2020-01-01T00:00:00Z";
        let stale_line = format!(
            r#"{{"account":"old-bank","username":"me","password":"VeryStrongUnique!999#XyZ","ts":"{stale_ts}","history":[]}}"#
        );
        let import_path = dir.path().join("seed.enc");
        sekrets_core::encryption::encryptor::encrypt_text_to_path(
            &stale_line,
            TEST_PASSWORD,
            &import_path,
        )
        .unwrap();

        let (mut vault, _) = Vault::import_as_new_vault(&import_path, TEST_PASSWORD).unwrap();
        vault.add("weak-site", "u1", "123456").unwrap();
        vault.add("dup-a", "u2", "SameP@ssw0rd!Strong99").unwrap();
        vault.add("dup-b", "u3", "SameP@ssw0rd!Strong99").unwrap();

        let health = vault.health_summary();
        assert_eq!(health.total, 4);
        assert_eq!(health.weak_count, 1);
        assert_eq!(health.reused_keys.len(), 2);
        assert_eq!(health.stale_keys.len(), 1);

        let weak_list =
            views::workspace::filter_credentials(&vault, "", HealthFilter::Weak, &health);
        assert_eq!(weak_list.len(), 1);
        assert_eq!(weak_list[0].account, "weak-site");

        let reused_list =
            views::workspace::filter_credentials(&vault, "", HealthFilter::Reused, &health);
        assert_eq!(reused_list.len(), 2);

        let stale_list =
            views::workspace::filter_credentials(&vault, "", HealthFilter::Stale, &health);
        assert_eq!(stale_list.len(), 1);
        assert_eq!(stale_list[0].account, "old-bank");

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::HealthFilterChanged(HealthFilter::Weak));
        let _ = app.view();
        match &app.screen {
            Some(Screen::Unlocked {
                view: UnlockedView::Browse { filter, .. },
                ..
            }) => assert_eq!(*filter, HealthFilter::Weak),
            _ => panic!("expected Browse view"),
        }

        let _ = app.update(Message::SearchChanged("weak".to_string()));
        let _ = app.update(Message::ResetFilters);
        match &app.screen {
            Some(Screen::Unlocked {
                view: UnlockedView::Browse { query, filter, .. },
                ..
            }) => {
                assert!(query.is_empty());
                assert_eq!(*filter, HealthFilter::All);
            }
            _ => panic!("expected Browse view"),
        }
    }

    #[test]
    fn per_entry_history_reveal_and_copy_with_clipboard_timer() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "pass-v1").unwrap();
        vault.update("github", "alice", "pass-v2").unwrap();
        vault.update("github", "alice", "pass-v3").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::CredentialSelected(
            "github".to_string(),
            "alice".to_string(),
        ));

        // Toggle history entry 1 only; entry 0 remains hidden
        let _ = app.update(Message::HistoryRevealToggled(1));
        match &app.screen {
            Some(Screen::Unlocked {
                view:
                    UnlockedView::Browse {
                        revealed,
                        history_revealed,
                        ..
                    },
                ..
            }) => {
                assert!(!*revealed);
                assert!(history_revealed.contains(&1));
                assert!(!history_revealed.contains(&0));
            }
            _ => panic!("expected Browse view"),
        }

        // Toggle entry 1 back to hidden
        let _ = app.update(Message::HistoryRevealToggled(1));
        match &app.screen {
            Some(Screen::Unlocked {
                view:
                    UnlockedView::Browse {
                        history_revealed, ..
                    },
                ..
            }) => assert!(history_revealed.is_empty()),
            _ => panic!("expected Browse view"),
        }

        // Copy historical password wires into 25s clipboard auto-clear
        let action =
            first_action(app.update(Message::CopyHistoryPassword(0, "pass-v2".to_string())))
                .expect("clipboard write action expected");
        assert!(matches!(
            action,
            Action::Clipboard(iced_runtime::clipboard::Action::Write { .. })
        ));
        assert_eq!(
            app.clipboard_copied_at.as_ref().map(|(_, s)| s.as_str()),
            Some("pass-v2")
        );
        match &app.screen {
            Some(Screen::Unlocked {
                view:
                    UnlockedView::Browse {
                        copied_feedback: Some((CopyFeedbackTarget::History(0), _)),
                        ..
                    },
                ..
            }) => {}
            _ => panic!("expected History(0) copy feedback"),
        }
    }

    #[test]
    fn copy_username_clears_secret_countdown_and_writes_clipboard() {
        let mut app = unlocked_with(browse_view(
            String::new(),
            HealthFilter::All,
            Some(("github".to_string(), "alice".to_string())),
        ));
        let _ = app.update(Message::CopyPassword("secret-pw".to_string()));
        assert!(app.clipboard_copied_at.is_some());

        let action = first_action(app.update(Message::CopyUsername("alice".to_string())))
            .expect("clipboard write expected");
        assert!(matches!(
            action,
            Action::Clipboard(iced_runtime::clipboard::Action::Write { .. })
        ));
        assert!(
            app.clipboard_copied_at.is_none(),
            "copying non-secret username must clear password auto-clear countdown"
        );
    }

    #[test]
    fn theme_toggle_switches_between_dark_and_light_and_renders() {
        let mut app = unlocked_with(browse_view(String::new(), HealthFilter::All, None));
        assert_eq!(app.theme_mode, ThemeMode::Dark);
        let _ = app.view();

        let _ = app.update(Message::ToggleTheme);
        assert_eq!(app.theme_mode, ThemeMode::Light);
        let _ = app.view();

        let _ = app.update(Message::ToggleTheme);
        assert_eq!(app.theme_mode, ThemeMode::Dark);
    }

    #[test]
    fn keyboard_shortcuts_and_arrow_navigation() {
        let cmd = Modifiers::COMMAND;
        assert!(matches!(
            handle_key_press(Key::Character("f".into()), cmd, false),
            Some(Message::ShortcutFocusSearch)
        ));
        assert!(matches!(
            handle_key_press(Key::Character("n".into()), cmd, false),
            Some(Message::ShortcutNewCredential)
        ));
        assert!(matches!(
            handle_key_press(Key::Character("l".into()), cmd, false),
            Some(Message::LockNow)
        ));
        assert!(matches!(
            handle_key_press(Key::Named(Named::Escape), Modifiers::empty(), false),
            Some(Message::EscapePressed)
        ));
        assert!(matches!(
            handle_key_press(Key::Named(Named::Tab), Modifiers::SHIFT, true),
            Some(Message::FocusCycle { reverse: true })
        ));

        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("alpha", "u1", "pw1").unwrap();
        vault.add("beta", "u2", "pw2").unwrap();
        let mut app = unlocked_app_with_vault(vault);

        let _ = app.update(Message::SelectAdjacentCredential(1));
        match &app.screen {
            Some(Screen::Unlocked {
                view: UnlockedView::Browse { selected, .. },
                ..
            }) => assert_eq!(selected, &Some(("alpha".to_string(), "u1".to_string()))),
            _ => panic!("expected Browse"),
        }
        let _ = app.update(Message::SelectAdjacentCredential(1));
        match &app.screen {
            Some(Screen::Unlocked {
                view: UnlockedView::Browse { selected, .. },
                ..
            }) => assert_eq!(selected, &Some(("beta".to_string(), "u2".to_string()))),
            _ => panic!("expected Browse"),
        }
    }

    // ---------------------------------------------------------------------------------
    // Async Edit, Rename (preserving history), Delete, ChangeMP, SwitchVersion
    // ---------------------------------------------------------------------------------

    #[test]
    fn edit_submitted_add_drives_task_and_selects_saved_credential() {
        let mut app = unlocked_with(UnlockedView::Edit {
            key: None,
            account: "github".to_string(),
            username: "alice".to_string(),
            password: Zeroizing::new("hunter2".to_string()),
            show_password: false,
            generator: GeneratorOptions::default(),
            return_query: "git".to_string(),
            return_filter: HealthFilter::All,
            return_selected: None,
            error: None,
        });

        let messages = drive_task(app.update(Message::EditSubmitted));
        assert!(matches!(
            app.screen,
            Some(Screen::Working {
                op: WorkingKind::SavingCredential,
                ..
            })
        ));
        for m in messages {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                view:
                    UnlockedView::Browse {
                        query, selected, ..
                    },
                ..
            }) => {
                assert_eq!(query, "git");
                assert_eq!(selected, &Some(("github".to_string(), "alice".to_string())));
                assert_eq!(vault.get("github", "alice").unwrap().password, "hunter2");
            }
            _ => panic!("expected Browse view after add"),
        }
    }

    #[test]
    fn edit_submitted_rename_preserves_history_and_moves_to_new_key() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "v1-pass").unwrap();
        vault.update("github", "alice", "v2-pass").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::NavigateToEdit(
            "github".to_string(),
            "alice".to_string(),
        ));
        let _ = app.update(Message::EditAccountChanged("gitlab".to_string()));
        let _ = app.update(Message::EditUsernameChanged("alice2".to_string()));
        let _ = app.update(Message::EditPasswordChanged("v3-pass".to_string()));

        let messages = drive_task(app.update(Message::EditSubmitted));
        for m in messages {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                view: UnlockedView::Browse { selected, .. },
                ..
            }) => {
                assert!(vault.get("github", "alice").is_none());
                let cred = vault.get("gitlab", "alice2").expect("renamed cred exists");
                assert_eq!(cred.password, "v3-pass");
                assert_eq!(cred.history.len(), 2, "history must be preserved on rename");
                assert_eq!(cred.history[0].password, "v2-pass");
                assert_eq!(cred.history[1].password, "v1-pass");
                assert_eq!(
                    selected,
                    &Some(("gitlab".to_string(), "alice2".to_string()))
                );
            }
            _ => panic!("expected Browse view"),
        }
    }

    #[test]
    fn edit_submitted_duplicate_add_and_rename_collision_preserve_data() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "secret").unwrap();
        vault.add("gitlab", "bob", "other-secret").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::NavigateToEdit(
            "github".to_string(),
            "alice".to_string(),
        ));
        let _ = app.update(Message::EditAccountChanged("gitlab".to_string()));
        let _ = app.update(Message::EditUsernameChanged("bob".to_string()));
        let _ = app.update(Message::EditPasswordChanged("hijacked".to_string()));

        let messages = drive_task(app.update(Message::EditSubmitted));
        for m in messages {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                view: UnlockedView::Edit { error, .. },
                ..
            }) => {
                assert!(error.is_some());
                assert_eq!(vault.get("github", "alice").unwrap().password, "secret");
                assert_eq!(vault.get("gitlab", "bob").unwrap().password, "other-secret");
            }
            _ => panic!("expected Edit view with collision error"),
        }
    }

    #[test]
    fn generate_password_respects_generator_options_and_reveals_password() {
        let mut app = unlocked_with(UnlockedView::Edit {
            key: None,
            account: "github".to_string(),
            username: "alice".to_string(),
            password: Zeroizing::new(String::new()),
            show_password: false,
            generator: GeneratorOptions::default(),
            return_query: String::new(),
            return_filter: HealthFilter::All,
            return_selected: None,
            error: None,
        });
        let _ = app.update(Message::GeneratorLengthChanged(28));
        let _ = app.update(Message::GeneratorSymbolsToggled(false));
        let _ = app.update(Message::GeneratePassword);

        match &app.screen {
            Some(Screen::Unlocked {
                view:
                    UnlockedView::Edit {
                        password,
                        show_password,
                        ..
                    },
                ..
            }) => {
                assert_eq!(password.len(), 28);
                assert!(*show_password, "generated password must be auto-revealed");
                assert!(password.chars().all(|c| c.is_ascii_alphanumeric()));
            }
            _ => panic!("expected Edit view"),
        }
    }

    #[test]
    fn delete_confirmed_drives_task_removes_credential_and_preserves_query() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "hunter2").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::SearchChanged("git".to_string()));
        let _ = app.update(Message::DeleteRequested(
            "github".to_string(),
            "alice".to_string(),
        ));
        let messages = drive_task(app.update(Message::DeleteConfirmed));
        for m in messages {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                view:
                    UnlockedView::Browse {
                        query, selected, ..
                    },
                ..
            }) => {
                assert_eq!(query, "git");
                assert!(selected.is_none());
                assert!(vault.get("github", "alice").is_none());
            }
            _ => panic!("expected Browse view"),
        }
    }

    #[test]
    fn change_mp_submitted_validation_and_async_completion() {
        let mut app = unlocked_with(UnlockedView::ChangeMasterPassword {
            new: Zeroizing::new("new-pass".to_string()),
            confirm: Zeroizing::new("mismatch".to_string()),
            show_new: false,
            show_confirm: false,
            return_query: "q".to_string(),
            return_filter: HealthFilter::All,
            return_selected: None,
            error: None,
        });
        let _ = app.update(Message::ChangeMpSubmitted);
        assert!(matches!(
            app.screen,
            Some(Screen::Unlocked {
                view: UnlockedView::ChangeMasterPassword {
                    error: Some(VaultError::Validation(_)),
                    ..
                },
                ..
            })
        ));

        let _ = app.update(Message::ChangeMpNewChanged(
            "brand-new-master-pw".to_string(),
        ));
        let _ = app.update(Message::ChangeMpConfirmChanged(
            "brand-new-master-pw".to_string(),
        ));
        let messages = drive_task(app.update(Message::ChangeMpSubmitted));
        for m in messages {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked {
                session_password,
                view: UnlockedView::Browse { query, .. },
                ..
            }) => {
                assert_eq!(query, "q");
                assert_eq!(
                    session_password.as_ref().map(|z| z.as_str()),
                    Some("brand-new-master-pw")
                );
            }
            _ => panic!("expected Browse view"),
        }
        assert!(Vault::unlock("brand-new-master-pw").is_ok());
    }

    #[test]
    fn switch_version_requested_drives_task_to_restored_credentials() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("old-account", "alice", "hunter2").unwrap();
        let path = Vault::locate().unwrap();
        sekrets_core::secrets::version_manager::snapshot_current(&path).unwrap();
        vault.delete("old-account", "alice").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::NavigateToVersions);
        let _ = app.update(Message::VersionSelected(1));
        let _ = app.update(Message::SwitchVersionPasswordChanged(
            TEST_PASSWORD.to_string(),
        ));

        let messages = drive_task(app.update(Message::SwitchVersionRequested(1)));
        assert!(matches!(
            app.screen,
            Some(Screen::Working {
                op: WorkingKind::SwitchingVersion,
                ..
            })
        ));
        for m in messages {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                view: UnlockedView::Browse { .. },
                ..
            }) => assert!(vault.get("old-account", "alice").is_some()),
            _ => panic!("expected Browse view with restored credential"),
        }
    }

    #[test]
    fn auto_lock_while_async_working_in_flight_drops_vault_on_completion() {
        let vault = test_vault();
        let path = Vault::locate().unwrap();
        let mut app = SekretsApp {
            screen: Some(Screen::Working {
                vault_path: path,
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                last_activity: Instant::now() - Duration::from_secs(301),
                upgrade_banner_dismissed: false,
                op: WorkingKind::SavingCredential,
                view: Box::new(UnlockedView::Edit {
                    key: None,
                    account: "a".to_string(),
                    username: "u".to_string(),
                    password: Zeroizing::new("p".to_string()),
                    show_password: false,
                    generator: GeneratorOptions::default(),
                    return_query: String::new(),
                    return_filter: HealthFilter::All,
                    return_selected: None,
                    error: None,
                }),
            }),
            ..Default::default()
        };

        let _ = app.update(Message::Tick);
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));

        // When the in-flight operation returns `vault`, the app MUST stay Locked and drop `vault`.
        let _ = app.update(Message::EditCompleted(
            vault,
            Ok(("a".to_string(), "u".to_string())),
        ));
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));
    }

    // ---------------------------------------------------------------------------------
    // LockNow, Clipboard survival across auto-lock, and Tick cadence
    // ---------------------------------------------------------------------------------

    #[test]
    fn lock_now_transitions_to_locked_with_notice_and_preserves_clipboard_timer() {
        let mut app = unlocked_with(browse_view(String::new(), HealthFilter::All, None));
        let _ = app.update(Message::CopyPassword("s3cret".to_string()));
        assert!(app.clipboard_copied_at.is_some());

        let _ = app.update(Message::LockNow);
        match &app.screen {
            Some(Screen::Locked { notice, .. }) => assert!(notice.is_some()),
            _ => panic!("expected Locked screen"),
        }
        assert!(
            app.clipboard_copied_at.is_some(),
            "clipboard timer must survive manual lock"
        );
        assert_eq!(app.tick_interval(), Some(Duration::from_secs(1)));
    }

    #[test]
    fn clipboard_clear_survives_auto_lock_and_fires_on_locked_screen() {
        let vault = test_vault();
        let path = Vault::locate().unwrap();
        let mut app = SekretsApp {
            screen: Some(Screen::Unlocked {
                vault,
                vault_path: path,
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                view: browse_view(String::new(), HealthFilter::All, None),
                last_activity: Instant::now() - Duration::from_secs(301),
                upgrade_banner_dismissed: false,
            }),
            clipboard_copied_at: Some((
                Instant::now() - Duration::from_secs(26),
                Zeroizing::new("s3cret".to_string()),
            )),
            ..Default::default()
        };

        let action = first_action(app.update(Message::Tick)).expect("expected clipboard read");
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));
        assert!(matches!(
            action,
            Action::Clipboard(iced_runtime::clipboard::Action::Read { .. })
        ));
        assert!(app.clipboard_copied_at.is_none());

        let write_action = first_action(app.update(Message::ClipboardCheckedForClear {
            expected: "s3cret".to_string(),
            current: Some("s3cret".to_string()),
        }))
        .expect("expected clipboard write on Locked screen");
        match write_action {
            Action::Clipboard(iced_runtime::clipboard::Action::Write { contents, .. }) => {
                assert_eq!(contents, "");
            }
            _ => panic!("expected clipboard wipe"),
        }
    }

    #[test]
    fn clipboard_is_left_alone_when_overwritten_or_empty_and_does_not_reset_activity() {
        let vault = test_vault();
        let idle_since = Instant::now() - Duration::from_secs(299);
        let mut app = SekretsApp {
            screen: Some(Screen::Unlocked {
                vault,
                vault_path: Vault::locate().unwrap(),
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                view: browse_view(String::new(), HealthFilter::All, None),
                last_activity: idle_since,
                upgrade_banner_dismissed: false,
            }),
            ..Default::default()
        };

        let task1 = app.update(Message::ClipboardCheckedForClear {
            expected: "s3cret".to_string(),
            current: Some("user-copied-something-else".to_string()),
        });
        assert!(first_action(task1).is_none());

        let task2 = app.update(Message::ClipboardCheckedForClear {
            expected: "s3cret".to_string(),
            current: None,
        });
        assert!(first_action(task2).is_none());

        match &app.screen {
            Some(Screen::Unlocked { last_activity, .. }) => {
                assert_eq!(*last_activity, idle_since);
            }
            _ => panic!("expected Unlocked"),
        }
    }

    #[test]
    fn tick_interval_tracks_countdown_and_session_state() {
        let mut app = unlocked_with(browse_view(String::new(), HealthFilter::All, None));
        assert_eq!(app.tick_interval(), Some(Duration::from_secs(5)));

        app.clipboard_copied_at = Some((Instant::now(), Zeroizing::new("pw".to_string())));
        assert_eq!(app.tick_interval(), Some(Duration::from_secs(1)));

        let _ = app.update(Message::LockNow);
        assert_eq!(app.tick_interval(), Some(Duration::from_secs(1)));

        app.clipboard_copied_at = None;
        app.toast = None;
        assert_eq!(app.tick_interval(), None);
    }

    // ---------------------------------------------------------------------------------
    // .enc Import Flows (Pre-Unlock and Unlocked Merge / Replace)
    // ---------------------------------------------------------------------------------

    #[test]
    fn import_before_unlock_imports_v1_enc_file_and_unlocks_credentials() {
        let dir = TempTestDir::new("import_v1");
        let external_v1 = dir.path().join("legacy-backup.enc");
        sekrets_core::encryption::encryptor::encrypt_v1_for_test(
            "github - username: alice, password: old-v1-password",
            "import-pw",
            &external_v1,
        )
        .unwrap();

        let mut app = SekretsApp {
            screen: Some(Screen::NoVaultFound {
                path: default_vault_path(),
                password: Zeroizing::new(String::new()),
                confirm: Zeroizing::new(String::new()),
                show_password: false,
                show_confirm: false,
                error: None,
                creating: false,
            }),
            ..Default::default()
        };

        let _ = app.update(Message::NavigateToImportBeforeUnlock);
        let _ = app.update(Message::ImportFilePicked(Some(external_v1)));
        let _ = app.update(Message::ImportPasswordChanged("import-pw".to_string()));

        let task1 = app.update(Message::ImportSubmitted);
        let task2 = app.update(Message::ImportSubmitted);
        assert!(first_action(task2).is_none(), "double submit guard");

        for m in drive_task(task1) {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                session_password,
                view: UnlockedView::Browse { .. },
                ..
            }) => {
                assert_eq!(vault.format(), VaultFormat::V2QuantumHardened);
                assert_eq!(
                    vault.get("github", "alice").unwrap().password,
                    "old-v1-password"
                );
                assert_eq!(
                    session_password.as_ref().map(|z| z.as_str()),
                    Some("import-pw")
                );
                assert!(app.toast.is_some());
            }
            _ => panic!("expected Unlocked Browse after import"),
        }
    }

    #[test]
    fn import_before_unlock_wrong_password_shows_error_and_allows_cancel() {
        let dir = TempTestDir::new("import_err");
        let external = dir.path().join("ext.enc");
        sekrets_core::encryption::encryptor::encrypt_text_to_path(
            "github - username: a, password: b",
            "correct-pw",
            &external,
        )
        .unwrap();

        let mut app = SekretsApp {
            screen: Some(Screen::Locked {
                path: PathBuf::from("/tmp/sekrets.enc"),
                password: Zeroizing::new(String::new()),
                show_password: false,
                error: None,
                notice: None,
                unlocking: false,
            }),
            ..Default::default()
        };
        let _ = app.update(Message::NavigateToImportBeforeUnlock);
        let _ = app.update(Message::ImportPathChanged(external.display().to_string()));
        let _ = app.update(Message::ImportPasswordChanged("wrong-pw".to_string()));

        for m in drive_task(app.update(Message::ImportSubmitted)) {
            let _ = app.update(m);
        }

        assert!(matches!(
            app.screen,
            Some(Screen::ImportBeforeUnlock {
                error: Some(_),
                importing: false,
                ..
            })
        ));

        let _ = app.update(Message::ImportCancelled);
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));
    }

    #[test]
    fn import_unlocked_merge_and_replace_modes() {
        let dir = TempTestDir::new("import_modes");
        let ext_path = dir.path().join("other.enc");
        sekrets_core::encryption::encryptor::encrypt_text_to_path(
            "github - username: alice, password: from-import\nstripe - username: dev, password: stripe-pw",
            "ext-pw",
            &ext_path,
        )
        .unwrap();

        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "existing-pw").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::NavigateToImport);
        let _ = app.update(Message::ImportUseCurrentPasswordToggled(false));
        let _ = app.update(Message::ImportPathChanged(ext_path.display().to_string()));
        let _ = app.update(Message::ImportPasswordChanged("ext-pw".to_string()));
        let _ = app.update(Message::ImportModeSelected(ImportMode::Merge));

        for m in drive_task(app.update(Message::ImportSubmitted)) {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked { vault, .. }) => {
                assert_eq!(
                    vault.get("github", "alice").unwrap().password,
                    "existing-pw"
                );
                assert_eq!(vault.get("stripe", "dev").unwrap().password, "stripe-pw");
            }
            _ => panic!("expected Unlocked Browse after merge"),
        }

        // Now test Replace mode using current master password on a file encrypted with TEST_PASSWORD
        let same_pw_path = dir.path().join("replace.enc");
        sekrets_core::encryption::encryptor::encrypt_text_to_path(
            "only-new - username: root, password: replaced-pw",
            TEST_PASSWORD,
            &same_pw_path,
        )
        .unwrap();

        let _ = app.update(Message::NavigateToImport);
        let _ = app.update(Message::ImportPathChanged(
            same_pw_path.display().to_string(),
        ));
        let _ = app.update(Message::ImportModeSelected(ImportMode::Replace));

        for m in drive_task(app.update(Message::ImportSubmitted)) {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked { vault, .. }) => {
                assert!(vault.get("github", "alice").is_none());
                assert_eq!(
                    vault.get("only-new", "root").unwrap().password,
                    "replaced-pw"
                );
                assert!(!vault.list_versions().unwrap().is_empty());
            }
            _ => panic!("expected Unlocked Browse after replace"),
        }
    }

    // ---------------------------------------------------------------------------------
    // View rendering smoke tests & Executor sanity
    // ---------------------------------------------------------------------------------

    #[test]
    fn every_view_renders_cleanly_in_both_dark_and_light_themes() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "v1").unwrap();
        vault.update("github", "alice", "v2").unwrap();
        let path = Vault::locate().unwrap();
        sekrets_core::secrets::version_manager::snapshot_current(&path).unwrap();
        let versions = vault.list_versions().unwrap();

        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            for view in [
                browse_view(
                    String::new(),
                    HealthFilter::All,
                    Some(("github".to_string(), "alice".to_string())),
                ),
                browse_view(String::new(), HealthFilter::All, None),
                UnlockedView::Edit {
                    key: None,
                    account: "a".to_string(),
                    username: "u".to_string(),
                    password: Zeroizing::new("pw".to_string()),
                    show_password: true,
                    generator: GeneratorOptions::default(),
                    return_query: String::new(),
                    return_filter: HealthFilter::All,
                    return_selected: None,
                    error: None,
                },
                UnlockedView::DeleteConfirm {
                    key: ("github".to_string(), "alice".to_string()),
                    return_query: String::new(),
                    return_filter: HealthFilter::All,
                    error: None,
                },
                UnlockedView::ChangeMasterPassword {
                    new: Zeroizing::new("abc".to_string()),
                    confirm: Zeroizing::new("abc".to_string()),
                    show_new: false,
                    show_confirm: true,
                    return_query: String::new(),
                    return_filter: HealthFilter::All,
                    return_selected: None,
                    error: None,
                },
                UnlockedView::Versions {
                    versions: versions.clone(),
                    selected_version: Some(1),
                    version_password: Zeroizing::new(String::new()),
                    show_password: false,
                    return_query: String::new(),
                    return_filter: HealthFilter::All,
                    return_selected: None,
                    error: None,
                },
                UnlockedView::Import {
                    source_path: "/tmp/a.enc".to_string(),
                    password: Zeroizing::new(String::new()),
                    show_password: false,
                    use_current_password: true,
                    mode: ImportMode::Merge,
                    return_query: String::new(),
                    return_filter: HealthFilter::All,
                    return_selected: None,
                    error: None,
                },
            ] {
                let app = SekretsApp {
                    screen: Some(Screen::Unlocked {
                        vault: vault.clone(),
                        vault_path: path.clone(),
                        session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                        view,
                        last_activity: Instant::now(),
                        upgrade_banner_dismissed: false,
                    }),
                    theme_mode: mode,
                    clipboard_copied_at: Some((Instant::now(), Zeroizing::new("pw".to_string()))),
                    toast: Some(("Copied".to_string(), Instant::now())),
                };
                let _ = app.view();
            }
        }
    }

    #[test]
    fn the_configured_iced_executor_actually_runs_spawned_futures() {
        use iced::executor::{Default as DefaultExecutor, Executor};

        let executor = <DefaultExecutor as Executor>::new()
            .expect("the default executor must be constructible");
        let (sender, receiver) = std::sync::mpsc::channel();
        Executor::spawn(&executor, async move {
            let _ = sender.send(42);
        });

        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(10))
                .expect("the executor must actually run spawned futures"),
            42
        );
    }

    #[test]
    fn located_task_from_startup_drives_to_a_real_located_message() {
        Vault::create(TEST_PASSWORD).expect("create should succeed");
        let task = run_blocking(Vault::locate, Message::Located);
        let messages = drive_task(task);
        assert_eq!(messages.len(), 1);
        assert!(matches!(messages[0], Message::Located(Some(_))));
    }

    #[test]
    fn rename_without_password_change_preserves_history_without_duplicating() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "v1-pass").unwrap();
        vault.update("github", "alice", "v2-pass").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::NavigateToEdit(
            "github".to_string(),
            "alice".to_string(),
        ));
        let _ = app.update(Message::EditAccountChanged("github-work".to_string()));
        for m in drive_task(app.update(Message::EditSubmitted)) {
            let _ = app.update(m);
        }

        match &app.screen {
            Some(Screen::Unlocked { vault, .. }) => {
                let cred = vault.get("github-work", "alice").unwrap();
                assert_eq!(cred.password, "v2-pass");
                assert_eq!(cred.history.len(), 1);
                assert_eq!(cred.history[0].password, "v1-pass");
            }
            _ => panic!("expected Unlocked Browse"),
        }
    }

    #[test]
    fn lock_now_during_working_in_flight_drops_vault_on_completion() {
        let vault = test_vault();
        let path = Vault::locate().unwrap();
        let mut app = SekretsApp {
            screen: Some(Screen::Working {
                vault_path: path,
                session_password: Some(Zeroizing::new(TEST_PASSWORD.to_string())),
                last_activity: Instant::now(),
                upgrade_banner_dismissed: false,
                op: WorkingKind::DeletingCredential,
                view: Box::new(UnlockedView::DeleteConfirm {
                    key: ("a".to_string(), "u".to_string()),
                    return_query: String::new(),
                    return_filter: HealthFilter::All,
                    error: None,
                }),
            }),
            ..Default::default()
        };

        let _ = app.update(Message::LockNow);
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));

        let _ = app.update(Message::DeleteCompleted(vault, Ok(())));
        assert!(matches!(app.screen, Some(Screen::Locked { .. })));
    }

    #[test]
    fn delete_cancelled_restores_query_and_selection() {
        let mut vault = Vault::create(TEST_PASSWORD).unwrap();
        vault.add("github", "alice", "pw").unwrap();

        let mut app = unlocked_app_with_vault(vault);
        let _ = app.update(Message::SearchChanged("git".to_string()));
        let _ = app.update(Message::DeleteRequested(
            "github".to_string(),
            "alice".to_string(),
        ));
        let _ = app.update(Message::DeleteCancelled);

        match &app.screen {
            Some(Screen::Unlocked {
                vault,
                view:
                    UnlockedView::Browse {
                        query, selected, ..
                    },
                ..
            }) => {
                assert_eq!(query, "git");
                assert_eq!(selected, &Some(("github".to_string(), "alice".to_string())));
                assert!(vault.get("github", "alice").is_some());
            }
            _ => panic!("expected Browse view"),
        }
    }

    #[test]
    fn auth_and_transitional_screens_render_in_dark_and_light_and_window_icon_valid() {
        assert!(crate::icons::window_icon().is_some());
        let vault = test_vault();
        let path = Vault::locate().unwrap();

        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            for screen in [
                Screen::Locating,
                Screen::NoVaultFound {
                    path: path.clone(),
                    password: Zeroizing::new("Abc123!".to_string()),
                    confirm: Zeroizing::new("Abc123!".to_string()),
                    show_password: false,
                    show_confirm: true,
                    error: Some("Sample error".to_string()),
                    creating: false,
                },
                Screen::Locked {
                    path: path.clone(),
                    password: Zeroizing::new("pw".to_string()),
                    show_password: false,
                    error: Some(VaultError::WrongPassword),
                    notice: Some("Vault auto-locked.".to_string()),
                    unlocking: false,
                },
                Screen::ImportBeforeUnlock {
                    return_to_existing_vault: true,
                    vault_path: path.clone(),
                    source_path: "/tmp/old.enc".to_string(),
                    password: Zeroizing::new(String::new()),
                    show_password: false,
                    error: None,
                    importing: false,
                },
                Screen::MigrationPrompt {
                    vault: vault.clone(),
                    vault_path: path.clone(),
                    session_password: None,
                    last_activity: Instant::now(),
                },
                Screen::Migrating {
                    vault_path: path.clone(),
                    session_password: None,
                    last_activity: Instant::now(),
                },
            ] {
                let app = SekretsApp {
                    screen: Some(screen),
                    theme_mode: mode,
                    ..Default::default()
                };
                let _ = app.view();
            }
        }
    }
}

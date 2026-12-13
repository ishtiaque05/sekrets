use std::fmt;

use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use zeroize::Zeroize;

const MAX_HISTORY: usize = 5;

pub(crate) fn format_utc_string_local(ts: &str) -> String {
    if let Ok(utc) = ts.parse::<DateTime<Utc>>() {
        let local: DateTime<Local> = utc.into();
        local.format("%Y-%m-%d %I:%M %p %Z").to_string()
    } else {
        ts.to_string()
    }
}

pub(crate) fn format_system_time_local(t: std::time::SystemTime) -> String {
    let datetime: DateTime<Local> = t.into();
    datetime.format("%Y-%m-%d %I:%M %p %Z").to_string()
}

pub(crate) fn format_relative_age_from_utc(ts: &str) -> String {
    let Ok(utc) = ts.parse::<DateTime<Utc>>() else {
        return "Unknown".to_string();
    };
    let delta = Utc::now().signed_duration_since(utc);
    let mins = delta.num_minutes();
    if mins < 1 {
        return "Just now".to_string();
    }
    if mins < 60 {
        return format!("{mins}m ago");
    }
    let hours = delta.num_hours();
    if hours < 24 {
        return format!("{hours}h ago");
    }
    let days = delta.num_days();
    if days == 1 {
        return "1 day ago".to_string();
    }
    if days < 30 {
        return format!("{days} days ago");
    }
    let months = days / 30;
    if months < 12 {
        return if months == 1 {
            "1 month ago".to_string()
        } else {
            format!("{months} months ago")
        };
    }
    let years = days / 365;
    if years <= 1 {
        "1 year ago".to_string()
    } else {
        format!("{years} years ago")
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct HistoryEntry {
    pub password: String,
    pub ts: String,
}

impl fmt::Debug for HistoryEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HistoryEntry")
            .field("password", &"[REDACTED]")
            .field("ts", &self.ts)
            .finish()
    }
}

impl Drop for HistoryEntry {
    fn drop(&mut self) {
        self.password.zeroize();
    }
}

impl HistoryEntry {
    pub fn format_ts_local(&self) -> String {
        format_utc_string_local(&self.ts)
    }

    pub fn format_relative_age(&self) -> String {
        format_relative_age_from_utc(&self.ts)
    }
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Clone)]
pub struct Credential {
    pub account: String,
    pub username: String,
    pub password: String,
    pub ts: String,
    #[serde(default)]
    pub history: Vec<HistoryEntry>,
}

impl fmt::Debug for Credential {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credential")
            .field("account", &self.account)
            .field("username", &self.username)
            .field("password", &"[REDACTED]")
            .field("ts", &self.ts)
            .field("history_len", &self.history.len())
            .finish()
    }
}

impl Drop for Credential {
    fn drop(&mut self) {
        self.password.zeroize();
    }
}

impl Credential {
    pub fn new(account: String, username: String, password: String) -> Self {
        Self {
            account,
            username,
            password,
            ts: Utc::now().to_rfc3339(),
            history: Vec::new(),
        }
    }

    pub fn update_pass(&mut self, new_pass: String) {
        let old_entry = HistoryEntry {
            password: self.password.clone(),
            ts: self.ts.clone(),
        };

        // Insert at front (newest first)
        self.history.insert(0, old_entry);

        // Cap at MAX_HISTORY
        self.history.truncate(MAX_HISTORY);

        self.password.zeroize();
        self.password = new_pass;
        self.ts = Utc::now().to_rfc3339();
    }

    pub fn format_as_str(&self) -> String {
        format!(
            "{} - username: {}, password: {}",
            self.account, self.username, self.password
        )
    }

    /// Format the timestamp in the user's local timezone for display.
    pub fn format_ts_local(&self) -> String {
        format_utc_string_local(&self.ts)
    }

    /// Parses the UTC timestamp if valid RFC 3339.
    pub fn parse_ts(&self) -> Option<DateTime<Utc>> {
        self.ts.parse::<DateTime<Utc>>().ok()
    }

    /// Number of whole days since the password was last changed (clamped >= 0).
    pub fn age_days(&self) -> Option<i64> {
        self.parse_ts()
            .map(|utc| Utc::now().signed_duration_since(utc).num_days().max(0))
    }

    /// Human-readable relative age since the password was last changed.
    pub fn format_relative_age(&self) -> String {
        format_relative_age_from_utc(&self.ts)
    }

    /// Number of recorded historical password changes for this credential.
    pub fn change_count(&self) -> usize {
        self.history.len()
    }
}

#[cfg(test)]
mod tests;

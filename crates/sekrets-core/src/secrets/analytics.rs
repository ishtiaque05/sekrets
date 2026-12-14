use std::collections::{HashMap, HashSet};

use zxcvbn::zxcvbn;

use crate::secrets::credential_file_parser::CredentialHashMap;

pub const STALE_DAYS_THRESHOLD: i64 = 90;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordAnalysis {
    pub score: u8,
    pub label: &'static str,
    pub crack_time_display: String,
    pub warning: Option<String>,
    pub suggestions: Vec<String>,
    pub length: usize,
    pub has_upper: bool,
    pub has_lower: bool,
    pub has_digit: bool,
    pub has_symbol: bool,
}

impl PasswordAnalysis {
    pub fn strength_label(score: u8) -> &'static str {
        match score {
            0 => "Very Weak",
            1 => "Weak",
            2 => "Fair",
            3 => "Strong",
            _ => "Very Strong",
        }
    }

    pub fn is_weak(&self) -> bool {
        self.score <= 1
    }

    pub fn is_strong(&self) -> bool {
        self.score >= 3
    }
}

/// Evaluates password strength and crack-time estimate using `zxcvbn`.
pub fn analyze_password(password: &str, user_inputs: &[&str]) -> PasswordAnalysis {
    let has_upper = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_symbol = password
        .chars()
        .any(|c| !c.is_alphanumeric() && !c.is_whitespace());
    let length = password.chars().count();

    if password.is_empty() {
        return PasswordAnalysis {
            score: 0,
            label: PasswordAnalysis::strength_label(0),
            crack_time_display: "instant".to_string(),
            warning: Some("Password is empty".to_string()),
            suggestions: vec!["Enter or generate a strong password.".to_string()],
            length: 0,
            has_upper,
            has_lower,
            has_digit,
            has_symbol,
        };
    }

    let filtered_inputs: Vec<&str> = user_inputs
        .iter()
        .copied()
        .filter(|s| !s.trim().is_empty())
        .collect();

    match zxcvbn(password, &filtered_inputs) {
        Ok(entropy) => {
            let score = entropy.score().min(4);
            let crack_time_display = entropy
                .crack_times()
                .offline_slow_hashing_1e4_per_second()
                .to_string();
            let (warning, suggestions) = match entropy.feedback() {
                Some(fb) => (
                    fb.warning().map(|w| w.to_string()),
                    fb.suggestions().iter().map(|s| s.to_string()).collect(),
                ),
                None => (None, Vec::new()),
            };
            PasswordAnalysis {
                score,
                label: PasswordAnalysis::strength_label(score),
                crack_time_display,
                warning,
                suggestions,
                length,
                has_upper,
                has_lower,
                has_digit,
                has_symbol,
            }
        }
        Err(_) => PasswordAnalysis {
            score: 0,
            label: PasswordAnalysis::strength_label(0),
            crack_time_display: "unknown".to_string(),
            warning: None,
            suggestions: Vec::new(),
            length,
            has_upper,
            has_lower,
            has_digit,
            has_symbol,
        },
    }
}

#[derive(Debug, Clone, Default)]
pub struct VaultHealth {
    pub total: usize,
    pub strong_count: usize,
    pub fair_count: usize,
    pub weak_count: usize,
    pub weak_keys: HashSet<(String, String)>,
    pub reused_keys: HashSet<(String, String)>,
    pub reused_group_count: usize,
    pub stale_keys: HashSet<(String, String)>,
    pub health_score: u8,
}

pub fn summarize_vault_health(credentials: &CredentialHashMap) -> VaultHealth {
    if credentials.is_empty() {
        return VaultHealth {
            health_score: 100,
            ..Default::default()
        };
    }

    let mut health = VaultHealth {
        total: credentials.len(),
        ..Default::default()
    };

    let mut by_password: HashMap<&str, Vec<(String, String)>> = HashMap::new();
    let mut score_sum: u32 = 0;

    for (key, cred) in credentials {
        let analysis = analyze_password(&cred.password, &[&cred.account, &cred.username]);
        score_sum += u32::from(analysis.score);
        if analysis.is_strong() {
            health.strong_count += 1;
        } else if analysis.score == 2 {
            health.fair_count += 1;
        } else {
            health.weak_count += 1;
            health.weak_keys.insert(key.clone());
        }

        if let Some(days) = cred.age_days() {
            if days > STALE_DAYS_THRESHOLD {
                health.stale_keys.insert(key.clone());
            }
        }

        by_password
            .entry(cred.password.as_str())
            .or_default()
            .push(key.clone());
    }

    for keys in by_password.values() {
        if keys.len() > 1 {
            health.reused_group_count += 1;
            for key in keys {
                health.reused_keys.insert(key.clone());
            }
        }
    }

    // Weighted score out of 100: strength avg (70 pts) + uniqueness (20 pts) + freshness (10 pts).
    let total_f = credentials.len() as f32;
    let strength_ratio = (score_sum as f32) / (total_f * 4.0);
    let unique_ratio = 1.0 - (health.reused_keys.len() as f32 / total_f);
    let fresh_ratio = 1.0 - (health.stale_keys.len() as f32 / total_f);
    let computed = (strength_ratio * 70.0 + unique_ratio * 20.0 + fresh_ratio * 10.0)
        .round()
        .clamp(0.0, 100.0);
    health.health_score = computed as u8;

    health
}

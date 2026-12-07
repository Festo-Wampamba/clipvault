//! Typed user settings stored in `clipvault.db`'s `setting` table (ADR-0003).
//!
//! All three retention limits treat `0` as unlimited (mapped to `None` in [`Limits`]).

use std::time::Duration;

use rusqlite::{TransactionBehavior, params};

use crate::{Limits, Result, Store};

const KEY_MAX_ITEMS: &str = "max_items";
const KEY_MAX_AGE_DAYS: &str = "max_age_days";
const KEY_MAX_TOTAL_MB: &str = "max_total_mb";
const KEY_CLEAR_ON_STARTUP: &str = "clear_on_startup";
const KEY_PRIVATE_MODE: &str = "private_mode";
const KEY_HOTKEY: &str = "hotkey";
const KEY_THEME: &str = "theme";

pub const DEFAULT_HOTKEY: &str = "Ctrl+`";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    System,
    Dark,
    Light,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "system" => Some(Self::System),
            "dark" => Some(Self::Dark),
            "light" => Some(Self::Light),
            _ => None,
        }
    }
}

/// Every configurable ClipVault setting (stored in `clipvault.db`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Maximum unpinned clips to keep; `0` means unlimited.
    pub max_items: u64,
    /// Maximum age in days for unpinned clips; `0` means keep forever.
    pub max_age_days: u64,
    /// Maximum total unpinned storage in MiB; `0` means unlimited.
    pub max_total_mb: u64,
    /// Clear unpinned clips when the recorder/desktop app starts.
    pub clear_on_startup: bool,
    /// Suspend capturing new clips while still allowing search and recall.
    pub private_mode: bool,
    /// Global shortcut that toggles the popup window.
    pub hotkey: String,
    /// UI colour theme.
    pub theme: Theme,
}

impl Default for Settings {
    /// The defaults from README §7 and §9.3.
    fn default() -> Self {
        Self {
            max_items: 500,
            max_age_days: 30,
            max_total_mb: 1024,
            clear_on_startup: false,
            private_mode: false,
            hotkey: DEFAULT_HOTKEY.to_owned(),
            theme: Theme::System,
        }
    }
}

impl Settings {
    /// Converts user-facing limits (`0` = unlimited) into [`Limits`] for [`Store::prune`].
    pub fn limits(&self) -> Limits {
        Limits {
            max_items: (self.max_items > 0).then_some(self.max_items),
            max_age: (self.max_age_days > 0)
                .then(|| Duration::from_secs(self.max_age_days.saturating_mul(24 * 60 * 60))),
            max_total_bytes: (self.max_total_mb > 0)
                .then(|| self.max_total_mb.saturating_mul(1024 * 1024)),
        }
    }
}

impl Store {
    /// Reads all user settings from `clipvault.db`, falling back to [`Settings::default`]
    /// for keys that have not been written yet.
    pub fn settings(&self) -> Result<Settings> {
        let defaults = Settings::default();
        let read_u64 = |key: &str, fallback: u64| -> Result<u64> {
            Ok(self
                .setting(key)?
                .and_then(|v| v.trim().parse::<u64>().ok())
                .unwrap_or(fallback))
        };
        let read_bool = |key: &str, fallback: bool| -> Result<bool> {
            Ok(match self.setting(key)?.as_deref() {
                Some("on" | "true" | "1") => true,
                Some("off" | "false" | "0") => false,
                _ => fallback,
            })
        };
        let hotkey = self
            .setting(KEY_HOTKEY)?
            .filter(|v| !v.trim().is_empty())
            .unwrap_or(defaults.hotkey);
        let theme = self
            .setting(KEY_THEME)?
            .as_deref()
            .and_then(Theme::parse)
            .unwrap_or(defaults.theme);

        Ok(Settings {
            max_items: read_u64(KEY_MAX_ITEMS, defaults.max_items)?,
            max_age_days: read_u64(KEY_MAX_AGE_DAYS, defaults.max_age_days)?,
            max_total_mb: read_u64(KEY_MAX_TOTAL_MB, defaults.max_total_mb)?,
            clear_on_startup: read_bool(KEY_CLEAR_ON_STARTUP, defaults.clear_on_startup)?,
            private_mode: read_bool(KEY_PRIVATE_MODE, defaults.private_mode)?,
            hotkey,
            theme,
        })
    }

    /// Saves `settings` atomically and immediately applies the updated retention limits,
    /// returning how many unpinned clips were removed. `now` is Unix milliseconds.
    pub fn save_settings(&mut self, settings: &Settings, now: i64) -> Result<usize> {
        let on_off = |b: bool| if b { "on" } else { "off" };
        let max_items = settings.max_items.to_string();
        let max_age_days = settings.max_age_days.to_string();
        let max_total_mb = settings.max_total_mb.to_string();
        let hotkey = if settings.hotkey.trim().is_empty() {
            DEFAULT_HOTKEY
        } else {
            settings.hotkey.trim()
        };
        let pairs = [
            (KEY_MAX_ITEMS, max_items.as_str()),
            (KEY_MAX_AGE_DAYS, max_age_days.as_str()),
            (KEY_MAX_TOTAL_MB, max_total_mb.as_str()),
            (KEY_CLEAR_ON_STARTUP, on_off(settings.clear_on_startup)),
            (KEY_PRIVATE_MODE, on_off(settings.private_mode)),
            (KEY_HOTKEY, hotkey),
            (KEY_THEME, settings.theme.as_str()),
        ];

        let tx = self
            .conn_mut()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (key, value) in pairs {
            tx.execute(
                "INSERT INTO setting (key, value) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )?;
        }
        tx.commit()?;

        self.prune(&settings.limits(), now)
    }
}

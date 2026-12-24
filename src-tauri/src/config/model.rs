use crate::addons::{AddonInstance, CounterSession, TimerSession};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Serialize, Deserialize)]
pub(crate) struct ClockPosition {
    pub(crate) x: i32,
    pub(crate) y: i32,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct DisplayPreference {
    #[serde(default = "default_display_visible")]
    pub(crate) visible: bool,
    #[serde(default)]
    pub(crate) position: Option<ClockPosition>,
}

impl Default for DisplayPreference {
    fn default() -> Self {
        Self {
            visible: true,
            position: None,
        }
    }
}

fn default_display_visible() -> bool {
    true
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub(crate) struct PersistedConfig {
    #[serde(flatten)]
    pub(crate) settings: ClockSettings,
    // Missing on older installations means they should not see first-run help.
    // A fresh Default starts false and offers the tutorial.
    #[serde(default = "default_tutorial_seen")]
    pub(crate) tutorial_seen: bool,
    pub(crate) position: Option<ClockPosition>,
    #[serde(default)]
    pub(crate) displays: HashMap<String, DisplayPreference>,
    #[serde(default)]
    pub(crate) timer_session: TimerSession,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) pending_timer_notification_ids: Vec<String>,
    #[serde(default)]
    pub(crate) progress_timer_sessions: HashMap<String, TimerSession>,
    #[serde(default, rename = "counter_session", skip_serializing)]
    pub(crate) legacy_counter_session: CounterSession,
}

fn default_tutorial_seen() -> bool {
    true
}

fn default_auto_check_updates() -> bool {
    true
}

fn default_modifier() -> String {
    "Ctrl".into()
}

fn default_interaction_activation_mode() -> String {
    "immediate".into()
}

fn deserialize_interaction_activation_mode<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let mode = String::deserialize(deserializer)?;
    Ok(if mode == "near_hold" {
        "near".into()
    } else {
        mode
    })
}

fn default_palette_key() -> String {
    "Alt".into()
}

fn default_open_settings() -> String {
    "Ctrl+,".into()
}

fn default_quit() -> String {
    "Ctrl+Alt+Q".into()
}

fn default_timer_toggle() -> String {
    "Ctrl+Shift+S".into()
}

fn default_timer_reset() -> String {
    "Ctrl+Shift+R".into()
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct ShortcutSettings {
    #[serde(default = "default_modifier")]
    pub(crate) interaction_modifier: String,
    #[serde(
        default = "default_interaction_activation_mode",
        alias = "shift_activation_mode",
        deserialize_with = "deserialize_interaction_activation_mode"
    )]
    pub(crate) interaction_activation_mode: String,
    #[serde(default = "default_palette_key")]
    pub(crate) palette_key: String,
    #[serde(default = "default_open_settings")]
    pub(crate) open_settings: String,
    #[serde(default)]
    pub(crate) open_settings_enabled: bool,
    #[serde(default = "default_quit")]
    pub(crate) quit: String,
    #[serde(default)]
    pub(crate) quit_enabled: bool,
    #[serde(default = "default_timer_toggle")]
    pub(crate) timer_toggle: String,
    #[serde(default)]
    pub(crate) timer_toggle_enabled: bool,
    #[serde(default = "default_timer_reset")]
    pub(crate) timer_reset: String,
    #[serde(default)]
    pub(crate) timer_reset_enabled: bool,
}

impl Default for ShortcutSettings {
    fn default() -> Self {
        Self {
            interaction_modifier: default_modifier(),
            interaction_activation_mode: default_interaction_activation_mode(),
            palette_key: default_palette_key(),
            open_settings: default_open_settings(),
            open_settings_enabled: false,
            quit: default_quit(),
            quit_enabled: false,
            timer_toggle: default_timer_toggle(),
            timer_toggle_enabled: false,
            timer_reset: default_timer_reset(),
            timer_reset_enabled: false,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct ClockSettings {
    #[serde(default = "default_language")]
    pub(crate) language: String,
    pub(crate) colon_animation: String,
    pub(crate) number_animation: String,
    pub(crate) font_color: String,
    pub(crate) outline_color: String,
    pub(crate) outline_width: f32,
    pub(crate) font_size: u8,
    pub(crate) font_family: String,
    pub(crate) twenty_four_hour: bool,
    pub(crate) show_ampm: bool,
    pub(crate) time_layout: String,
    #[serde(default)]
    pub(crate) default_transparency_percent: u8,
    #[serde(default)]
    pub(crate) clock_background_enabled: bool,
    #[serde(default = "default_background_transparency_percent")]
    pub(crate) clock_background_transparency_percent: u8,
    #[serde(default)]
    pub(crate) show_only_on_hour: bool,
    #[serde(default)]
    pub(crate) show_on_half_hour: bool,
    #[serde(default = "default_auto_check_updates")]
    pub(crate) auto_check_updates: bool,
    #[serde(default)]
    pub(crate) palette_enabled: bool,
    #[serde(default)]
    pub(crate) shortcuts: ShortcutSettings,
    #[serde(default, skip_serializing)]
    pub(crate) timer_addon_enabled: bool,
    #[serde(default)]
    pub(crate) addons: Vec<AddonInstance>,
    #[serde(default, deserialize_with = "deserialize_addon_pairs")]
    pub(crate) addon_pairs: Vec<crate::addons::AddonPair>,
    #[serde(default = "default_counter_halo_intensity_percent")]
    pub(crate) counter_halo_intensity_percent: u8,
    #[serde(default)]
    pub(crate) counter_today_only: bool,
    #[serde(default = "default_counter_afk_stop_enabled")]
    pub(crate) counter_afk_stop_enabled: bool,
    #[serde(default = "default_counter_afk_idle_minutes")]
    pub(crate) counter_afk_idle_minutes: u16,
    #[serde(default = "default_counter_afk_grace_minutes")]
    pub(crate) counter_afk_grace_minutes: u16,
    #[serde(default = "default_counter_afk_continue_on_return")]
    pub(crate) counter_afk_continue_on_return: bool,
    #[serde(default)]
    pub(crate) timer_reset_warning_dismissed: bool,
    #[serde(default = "default_countdown_presets")]
    pub(crate) timer_countdown_presets: Vec<u16>,
    #[serde(default)]
    pub(crate) timer_preset_warning_dismissed: bool,
    #[serde(default = "default_countdown_presets")]
    pub(crate) progress_countdown_presets: Vec<u16>,
    #[serde(default)]
    pub(crate) progress_preset_warning_dismissed: bool,
    #[serde(default)]
    pub(crate) notifications: NotificationSettings,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct AddonNotificationSettings {
    pub(crate) mode: String,
    pub(crate) sound: String,
    pub(crate) always_read: bool,
}

impl Default for AddonNotificationSettings {
    fn default() -> Self {
        Self { mode: "inherit".into(), sound: "inherit".into(), always_read: false }
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct NotificationSettings {
    pub(crate) mode: String,
    pub(crate) sound: String,
    pub(crate) force_mode: bool,
    pub(crate) force_sound: bool,
    pub(crate) retention_seconds: u64,
    pub(crate) timer_snooze_minutes: u16,
    pub(crate) addons: HashMap<String, AddonNotificationSettings>,
}

impl Default for NotificationSettings {
    fn default() -> Self {
        Self {
            mode: "sound_message".into(), sound: "chime".into(),
            force_mode: false, force_sound: false, retention_seconds: 3600,
            timer_snooze_minutes: 5, addons: HashMap::new(),
        }
    }
}

fn deserialize_addon_pairs<'de, D>(
    deserializer: D,
) -> Result<Vec<crate::addons::AddonPair>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

impl Default for ClockSettings {
    fn default() -> Self {
        Self {
            language: default_language(),
            colon_animation: "pulse".into(),
            number_animation: "tick".into(),
            font_color: "#ffffff".into(),
            outline_color: "#000000".into(),
            outline_width: 1.5,
            font_size: 42,
            font_family: "Segoe UI".into(),
            twenty_four_hour: true,
            show_ampm: true,
            time_layout: "hms".into(),
            default_transparency_percent: 0,
            clock_background_enabled: false,
            clock_background_transparency_percent: default_background_transparency_percent(),
            show_only_on_hour: false,
            show_on_half_hour: false,
            auto_check_updates: true,
            palette_enabled: false,
            shortcuts: ShortcutSettings::default(),
            timer_addon_enabled: false,
            addons: Vec::new(),
            addon_pairs: Vec::new(),
            counter_halo_intensity_percent: default_counter_halo_intensity_percent(),
            counter_today_only: false,
            counter_afk_stop_enabled: default_counter_afk_stop_enabled(),
            counter_afk_idle_minutes: default_counter_afk_idle_minutes(),
            counter_afk_grace_minutes: default_counter_afk_grace_minutes(),
            counter_afk_continue_on_return: default_counter_afk_continue_on_return(),
            timer_reset_warning_dismissed: false,
            timer_countdown_presets: default_countdown_presets(),
            timer_preset_warning_dismissed: false,
            progress_countdown_presets: default_countdown_presets(),
            progress_preset_warning_dismissed: false,
            notifications: NotificationSettings::default(),
        }
    }
}

fn default_language() -> String {
    "system".into()
}

fn default_background_transparency_percent() -> u8 {
    16
}

fn default_countdown_presets() -> Vec<u16> {
    vec![10, 30, 60]
}

fn default_counter_halo_intensity_percent() -> u8 {
    50
}

fn default_counter_afk_stop_enabled() -> bool {
    true
}

fn default_counter_afk_idle_minutes() -> u16 {
    60
}

fn default_counter_afk_grace_minutes() -> u16 {
    5
}

fn default_counter_afk_continue_on_return() -> bool {
    true
}

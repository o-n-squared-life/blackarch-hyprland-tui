use serde::{Deserialize, Deserializer, Serialize};

use crate::utils::validate::validate_package_name;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ToolStatus {
    Installed,
    NotInstalled,
    UpdateAvailable,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlackArchTool {
    pub name: String,
    pub package_name: String,
    pub category: Option<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub executable: Option<String>,
    pub executables: Vec<String>,
    pub status: ToolStatus,
    pub favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackageSearchResult {
    pub repository: String,
    pub name: String,
    pub version: Option<String>,
    pub groups: Vec<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PackageInfo {
    pub repository: Option<String>,
    pub name: String,
    pub version: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub groups: Vec<String>,
    pub licenses: Vec<String>,
    pub installed: bool,
    pub executables: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UserState {
    pub favorites: Vec<String>,
    pub recent: Vec<RecentTool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecentTool {
    pub package_name: String,
    #[serde(default)]
    pub executable: Option<String>,
    pub last_used: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionMenuItem {
    RunInTerminal,
    InstallOrUpdate,
    Remove,
    ToggleFavorite,
    CopyCommand,
    RefreshDetails,
    PackageInfo,
    Cancel,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActionMenuState {
    pub visible: bool,
    pub selected_index: usize,
    pub items: Vec<ActionMenuItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ConfirmAction {
    InstallPackages { packages: Vec<String> },
    RemovePackage { package_name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct InstallQueue {
    pub packages: Vec<String>,
}

impl InstallQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, package_name: String) -> bool {
        if !validate_package_name(&package_name) || self.contains(&package_name) {
            return false;
        }
        self.packages.push(package_name);
        true
    }

    pub fn remove(&mut self, package_name: &str) -> bool {
        if let Some(index) = self
            .packages
            .iter()
            .position(|package| package == package_name)
        {
            self.packages.remove(index);
            true
        } else {
            false
        }
    }

    pub fn toggle(&mut self, package_name: String) -> bool {
        if self.remove(&package_name) {
            false
        } else {
            self.add(package_name)
        }
    }

    pub fn contains(&self, package_name: &str) -> bool {
        self.packages.iter().any(|package| package == package_name)
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.packages.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.packages.is_empty()
    }

    pub fn len(&self) -> usize {
        self.packages.len()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfirmModalState {
    pub visible: bool,
    pub title: String,
    pub message: String,
    pub command_preview: Option<String>,
    pub confirm_label: String,
    pub cancel_label: String,
    pub selected_confirm: bool,
    pub action: Option<ConfirmAction>,
}

impl Default for ActionMenuState {
    fn default() -> Self {
        Self {
            visible: false,
            selected_index: 0,
            items: vec![
                ActionMenuItem::RunInTerminal,
                ActionMenuItem::InstallOrUpdate,
                ActionMenuItem::Remove,
                ActionMenuItem::ToggleFavorite,
                ActionMenuItem::CopyCommand,
                ActionMenuItem::RefreshDetails,
                ActionMenuItem::PackageInfo,
                ActionMenuItem::Cancel,
            ],
        }
    }
}

impl Default for ConfirmModalState {
    fn default() -> Self {
        Self {
            visible: false,
            title: String::new(),
            message: String::new(),
            command_preview: None,
            confirm_label: "Confirm".to_string(),
            cancel_label: "Cancel".to_string(),
            selected_confirm: false,
            action: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasswordInputModalState {
    pub visible: bool,
    pub title: String,
    pub message: String,
    pub password: String,
    pub confirm_label: String,
    pub cancel_label: String,
    pub action: Option<ConfirmAction>,
}

impl Default for PasswordInputModalState {
    fn default() -> Self {
        Self {
            visible: false,
            title: String::new(),
            message: String::new(),
            password: String::new(),
            confirm_label: "OK".to_string(),
            cancel_label: "Cancel".to_string(),
            action: None,
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BlackArchCategory {
    pub name: String,
    pub tool_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    #[serde(default)]
    pub ui: UiConfig,
    #[serde(default)]
    pub pacman: PacmanConfig,
    #[serde(default)]
    pub terminal: TerminalConfig,
    #[serde(default)]
    pub splash: SplashConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UiConfig {
    pub theme: String,
    pub show_icons: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PacmanConfig {
    pub prefer_cache: bool,
    pub sync_on_start: bool,
    pub max_package_info_jobs: usize,
    #[serde(default = "default_pacman_write_method")]
    pub write_method: PacmanWriteMethod,
    #[serde(default = "default_auto_refresh_after_write")]
    pub auto_refresh_after_write: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PacmanWriteMethod {
    TerminalSudo,
    Pkexec,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TerminalConfig {
    pub program: String,
    pub runner_class: String,
    #[serde(default = "default_pacman_runner_class")]
    pub pacman_runner_class: String,
    #[serde(default)]
    pub hold_after_run: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SplashConfig {
    #[serde(default = "default_splash_enabled")]
    pub enabled: bool,
    #[serde(default, deserialize_with = "deserialize_splash_logo_mode")]
    pub logo_mode: SplashLogoModeConfig,
    #[serde(default = "default_splash_logo_path")]
    pub logo_path: Option<String>,
    #[serde(default = "default_splash_ascii_logo")]
    pub ascii_logo: String,
    #[serde(default = "default_splash_minimum_duration_ms")]
    pub minimum_duration_ms: u64,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum SplashLogoModeConfig {
    #[default]
    Auto,
    Image,
    Ascii,
    None,
}

impl<'de> Deserialize<'de> for SplashLogoModeConfig {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(Self::from_config_str(&value))
    }
}

impl SplashLogoModeConfig {
    pub fn from_config_str(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Self::Auto,
            "image" => Self::Image,
            "ascii" => Self::Ascii,
            "none" => Self::None,
            _ => Self::Auto,
        }
    }
}

fn default_pacman_write_method() -> PacmanWriteMethod {
    PacmanWriteMethod::TerminalSudo
}

fn default_auto_refresh_after_write() -> bool {
    true
}

fn default_splash_enabled() -> bool {
    true
}

fn default_splash_logo_path() -> Option<String> {
    Some("~/.config/blackarch-hypr-tui/logo.png".to_string())
}

fn default_splash_ascii_logo() -> String {
    "default".to_string()
}

fn default_splash_minimum_duration_ms() -> u64 {
    2_000
}

fn deserialize_splash_logo_mode<'de, D>(
    deserializer: D,
) -> std::result::Result<SplashLogoModeConfig, D::Error>
where
    D: Deserializer<'de>,
{
    SplashLogoModeConfig::deserialize(deserializer)
}

fn default_pacman_runner_class() -> String {
    "blackarch-pacman-runner".to_string()
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            theme: "catppuccin-mocha".to_string(),
            show_icons: true,
        }
    }
}

impl Default for PacmanConfig {
    fn default() -> Self {
        Self {
            prefer_cache: true,
            sync_on_start: false,
            max_package_info_jobs: 8,
            write_method: PacmanWriteMethod::TerminalSudo,
            auto_refresh_after_write: true,
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            program: "kitty".to_string(),
            runner_class: "blackarch-tool-runner".to_string(),
            pacman_runner_class: "blackarch-pacman-runner".to_string(),
            hold_after_run: false,
        }
    }
}

impl Default for SplashConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            logo_mode: SplashLogoModeConfig::Auto,
            logo_path: default_splash_logo_path(),
            ascii_logo: default_splash_ascii_logo(),
            minimum_duration_ms: default_splash_minimum_duration_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CacheMetadata {
    pub generated_at: String,
    pub tool_count: usize,
}

#[cfg(test)]
mod config_tests {
    use super::*;

    #[test]
    fn default_config_includes_splash_defaults() {
        let config = AppConfig::default();

        assert!(config.splash.enabled);
        assert_eq!(config.splash.logo_mode, SplashLogoModeConfig::Auto);
        assert_eq!(
            config.splash.logo_path.as_deref(),
            Some("~/.config/blackarch-hypr-tui/logo.png")
        );
        assert_eq!(config.splash.minimum_duration_ms, 2_000);
    }

    #[test]
    fn splash_logo_modes_parse_from_toml() {
        for (value, expected) in [
            ("auto", SplashLogoModeConfig::Auto),
            ("image", SplashLogoModeConfig::Image),
            ("ascii", SplashLogoModeConfig::Ascii),
            ("none", SplashLogoModeConfig::None),
        ] {
            let config: AppConfig = toml::from_str(&format!("[splash]\nlogo_mode = \"{value}\"\n"))
                .expect("config should parse");

            assert_eq!(config.splash.logo_mode, expected);
        }
    }

    #[test]
    fn invalid_splash_logo_mode_falls_back_to_auto() {
        let config: AppConfig = toml::from_str("[splash]\nlogo_mode = \"bad\"\n")
            .expect("invalid logo mode should not fail config parsing");

        assert_eq!(config.splash.logo_mode, SplashLogoModeConfig::Auto);
    }

    #[test]
    fn existing_config_without_splash_still_parses() {
        let config: AppConfig = toml::from_str(
            r#"
            [ui]
            theme = "catppuccin-mocha"
            show_icons = true

            [pacman]
            prefer_cache = true
            sync_on_start = false
            max_package_info_jobs = 8

            [terminal]
            program = "kitty"
            runner_class = "blackarch-tool-runner"
            "#,
        )
        .expect("legacy config should parse");

        assert_eq!(config.splash, SplashConfig::default());
    }
}

// #[test]
// fn install_queue_removes_package() {
//     let mut queue = InstallQueue::new();
//     assert!(queue.add("sqlmap".to_string()));
//     assert!(queue.remove("sqlmap"));
//     assert!(queue.is_empty());
// }

// #[test]
// fn install_queue_toggles_package() {
//     let mut queue = InstallQueue::new();
//     assert!(queue.toggle("sqlmap".to_string()));
//     assert!(queue.contains("sqlmap"));
//     assert!(!queue.toggle("sqlmap".to_string()));
//     assert!(!queue.contains("sqlmap"));
// }

// #[test]
// fn install_queue_rejects_invalid_package() {
//     let mut queue = InstallQueue::new();
//     assert!(!queue.add("bad/name".to_string()));
//     assert!(queue.is_empty());
// }

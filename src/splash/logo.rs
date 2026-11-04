use std::{env, path::PathBuf};

use crate::models::{AppConfig, SplashLogoModeConfig};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplashLogoMode {
    Auto,
    Image,
    Ascii,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum TerminalImageCapability {
    Kitty,
    Sixel,
    ITerm2,
    Unknown,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplashLogoState {
    pub enabled: bool,
    pub mode: SplashLogoMode,
    pub configured_image_path: Option<PathBuf>,
    pub image_path: Option<PathBuf>,
    pub image_available: bool,
    pub image_error: Option<String>,
    pub fallback_used: bool,
    pub capability: TerminalImageCapability,
}

impl Default for SplashLogoState {
    fn default() -> Self {
        load_splash_logo_state(&AppConfig::default())
    }
}

impl From<SplashLogoModeConfig> for SplashLogoMode {
    fn from(value: SplashLogoModeConfig) -> Self {
        match value {
            SplashLogoModeConfig::Auto => Self::Auto,
            SplashLogoModeConfig::Image => Self::Image,
            SplashLogoModeConfig::Ascii => Self::Ascii,
            SplashLogoModeConfig::None => Self::None,
        }
    }
}

pub fn load_splash_logo_state(config: &AppConfig) -> SplashLogoState {
    let mode = SplashLogoMode::from(config.splash.logo_mode);
    let capability = detect_image_capability();
    let configured_image_path = config.splash.logo_path.as_deref().map(expand_tilde_path);
    let project_fallback = project_logo_path().filter(|path| path.exists());
    let configured_exists = configured_image_path
        .as_ref()
        .is_some_and(|path| path.exists());
    let image_path = if configured_exists {
        configured_image_path.clone()
    } else {
        project_fallback
    };
    let image_available = image_path.as_ref().is_some_and(|path| path.exists());
    let image_feature_enabled = cfg!(feature = "image-logo");
    let capability_supported = matches!(
        capability,
        TerminalImageCapability::Kitty
            | TerminalImageCapability::Sixel
            | TerminalImageCapability::ITerm2
            | TerminalImageCapability::Unknown
    );

    let mut image_error = None;
    let mut fallback_used = false;

    if config.splash.enabled && matches!(mode, SplashLogoMode::Auto | SplashLogoMode::Image) {
        if !image_available {
            image_error = Some("image logo file not found".to_string());
            fallback_used = matches!(mode, SplashLogoMode::Image);
        } else if !image_feature_enabled {
            image_error = Some("image-logo feature is disabled".to_string());
            fallback_used = true;
        } else if !capability_supported {
            image_error = Some("terminal image protocol is unsupported".to_string());
            fallback_used = true;
        }
    }

    SplashLogoState {
        enabled: config.splash.enabled,
        mode,
        configured_image_path,
        image_path,
        image_available,
        image_error,
        fallback_used,
        capability,
    }
}

pub fn expand_tilde_path(path: &str) -> PathBuf {
    if path == "~" {
        return dirs::home_dir().unwrap_or_else(|| PathBuf::from(path));
    }

    if let Some(rest) = path.strip_prefix("~/")
        && let Some(home_dir) = dirs::home_dir()
    {
        return home_dir.join(rest);
    }

    PathBuf::from(path)
}

pub fn should_use_image_logo(state: &SplashLogoState) -> bool {
    state.enabled
        && matches!(state.mode, SplashLogoMode::Auto | SplashLogoMode::Image)
        && state.image_available
        && cfg!(feature = "image-logo")
        && !matches!(state.capability, TerminalImageCapability::Unsupported)
}

pub fn should_use_ascii_logo(state: &SplashLogoState) -> bool {
    state.enabled
        && match state.mode {
            SplashLogoMode::Auto => !should_use_image_logo(state),
            SplashLogoMode::Image => !should_use_image_logo(state),
            SplashLogoMode::Ascii => true,
            SplashLogoMode::None => false,
        }
}

pub fn detect_image_capability() -> TerminalImageCapability {
    if env::var_os("KITTY_WINDOW_ID").is_some() {
        return TerminalImageCapability::Kitty;
    }

    let term = env::var("TERM").unwrap_or_default().to_ascii_lowercase();
    if term.contains("kitty") {
        return TerminalImageCapability::Kitty;
    }

    let term_program = env::var("TERM_PROGRAM").unwrap_or_default();
    if term_program == "WezTerm" {
        return TerminalImageCapability::Sixel;
    }
    if term_program.contains("iTerm") {
        return TerminalImageCapability::ITerm2;
    }

    TerminalImageCapability::Unsupported
}

fn project_logo_path() -> Option<PathBuf> {
    Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/logo.png"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{AppConfig, SplashLogoModeConfig};

    fn config_with_mode(mode: SplashLogoModeConfig) -> AppConfig {
        let mut config = AppConfig::default();
        config.splash.logo_mode = mode;
        config
    }

    #[test]
    fn none_mode_disables_image_and_ascii() {
        let state = load_splash_logo_state(&config_with_mode(SplashLogoModeConfig::None));

        assert!(!should_use_image_logo(&state));
        assert!(!should_use_ascii_logo(&state));
    }

    #[test]
    fn ascii_mode_always_uses_ascii() {
        let state = load_splash_logo_state(&config_with_mode(SplashLogoModeConfig::Ascii));

        assert!(!should_use_image_logo(&state));
        assert!(should_use_ascii_logo(&state));
    }

    #[test]
    fn missing_configured_image_path_falls_back_to_ascii_in_auto_mode() {
        let mut config = config_with_mode(SplashLogoModeConfig::Auto);
        config.splash.logo_path = Some("/definitely/missing/logo.png".to_string());
        let state = load_splash_logo_state(&config);

        assert!(!should_use_image_logo(&state));
        assert!(should_use_ascii_logo(&state));
    }

    #[test]
    fn missing_image_path_in_image_mode_sets_fallback() {
        let mut config = config_with_mode(SplashLogoModeConfig::Image);
        config.splash.logo_path = Some("/definitely/missing/logo.png".to_string());
        let state = load_splash_logo_state(&config);

        assert!(!should_use_image_logo(&state));
        assert!(should_use_ascii_logo(&state));
        assert!(state.fallback_used);
    }

    #[test]
    fn project_asset_logo_is_detected_as_fallback() {
        let mut config = config_with_mode(SplashLogoModeConfig::Auto);
        config.splash.logo_path = Some("/definitely/missing/logo.png".to_string());
        let state = load_splash_logo_state(&config);

        assert_eq!(
            state.image_path.as_deref(),
            Some(
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("assets/logo.png")
                    .as_path()
            )
        );
        assert!(state.image_available);
    }

    #[test]
    fn tilde_path_expansion_does_not_panic() {
        let expanded = expand_tilde_path("~/logo.png");

        assert!(!expanded.as_os_str().is_empty());
    }
}

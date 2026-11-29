/// Large banner logo rendered during the splash screen.
///
/// Width budget: 82 columns (panel adapts up to 84 wide).
pub fn large_ascii_logo() -> Vec<&'static str> {
    vec![
        "██████╗  ██╗       ██████╗   ██████╗ ██╗  ██╗  ██████╗  ██████╗   ██████╗ ██╗  ██╗",
        "██╔══██╗ ██║      ██╔═══██╗ ██╔════╝ ██║ ██╔╝ ██╔═══██╗ ██╔══██╗ ██╔════╝ ██║  ██║",
        "██████╔╝ ██║      ██║   ██║ ██║      █████╔╝  ██║   ██║ ██████╔╝ ██║      ██████╔╝",
        "██╔══██╗ ██║      ██║   ██║ ██║      ██╔██╗   ██║   ██║ ██╔██╗   ██║      ██╔══██╗",
        "██████╔╝ ███████╗ ██████╔╝  ██████╗ ██║  ██╗ ██████╔╝ ██║  ██╗  ██████╗ ██║  ██╗  ",
        "╚═════╝  ╚══════╝ ╚═════╝  ╚═════╝  ╚═╝  ╚═╝ ╚═════╝  ╚═╝  ╚═╝ ╚═════╝  ╚═╝  ╚═╝  ",
    ]
}

pub fn small_ascii_logo() -> Vec<&'static str> {
    vec![">_ BlackArch TUI"]
}

pub fn text_logo() -> Vec<&'static str> {
    vec!["BlackArch TUI"]
}

pub fn select_ascii_logo(width: u16, height: u16) -> Vec<&'static str> {
    if width >= 80 && height >= 5 {
        large_ascii_logo()
    } else if width >= 22 && height >= 1 {
        small_ascii_logo()
    } else {
        text_logo()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_dimensions_return_large_logo() {
        assert_eq!(select_ascii_logo(80, 8), large_ascii_logo());
    }

    #[test]
    fn small_dimensions_return_small_logo() {
        assert_eq!(select_ascii_logo(24, 2), small_ascii_logo());
    }

    #[test]
    fn very_small_dimensions_return_text_logo() {
        assert_eq!(select_ascii_logo(12, 1), text_logo());
    }

    #[test]
    fn large_logo_lines_have_consistent_width() {
        let logo = large_ascii_logo();
        assert!(logo.len() >= 5);
        for line in &logo[..logo.len() - 1] {
            assert_eq!(
                line.chars().count(),
                logo[0].chars().count(),
                "banner line width mismatch: {line}"
            );
        }
    }
}

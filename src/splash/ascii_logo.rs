pub fn large_ascii_logo() -> Vec<&'static str> {
    vec![
        "      _______",
        " /\\ o o o\\",
        "/o \\ o o o\\_______",
        "<    >------>   o /|",
        " \\ o/  o   /_____/o|",
        "  \\/______/     |oo|",
        "       |   o   |o/",
        "       |_______|/",
    ]
}

pub fn small_ascii_logo() -> Vec<&'static str> {
    vec![">_ BlackArch TUI"]
}

pub fn text_logo() -> Vec<&'static str> {
    vec!["BlackArch TUI"]
}

pub fn select_ascii_logo(width: u16, height: u16) -> Vec<&'static str> {
    if width >= 28 && height >= 5 {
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
        assert_eq!(select_ascii_logo(40, 8), large_ascii_logo());
    }

    #[test]
    fn small_dimensions_return_small_logo() {
        assert_eq!(select_ascii_logo(24, 2), small_ascii_logo());
    }

    #[test]
    fn very_small_dimensions_return_text_logo() {
        assert_eq!(select_ascii_logo(12, 1), text_logo());
    }
}

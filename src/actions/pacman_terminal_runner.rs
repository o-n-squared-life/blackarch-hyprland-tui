use std::process::{Child, Command};

use crate::{
    actions::terminal_runner,
    error::{AppError, Result},
    utils::validate::{validate_package_name, validate_terminal_class, validate_terminal_program},
};

pub fn run_install_in_terminal(
    terminal_program: &str,
    class_name: &str,
    packages: &[String],
) -> Result<Child> {
    if !terminal_runner::terminal_exists(terminal_program) {
        return Err(AppError::Config(format!(
            "terminal program not found in PATH: {terminal_program}"
        )));
    }

    build_install_terminal_command(terminal_program, class_name, packages)?
        .spawn()
        .map_err(Into::into)
}

pub fn run_remove_in_terminal(
    terminal_program: &str,
    class_name: &str,
    package_name: &str,
) -> Result<Child> {
    if !terminal_runner::terminal_exists(terminal_program) {
        return Err(AppError::Config(format!(
            "terminal program not found in PATH: {terminal_program}"
        )));
    }

    build_remove_terminal_command(terminal_program, class_name, package_name)?
        .spawn()
        .map_err(Into::into)
}

pub(crate) fn build_install_terminal_command(
    terminal_program: &str,
    class_name: &str,
    packages: &[String],
) -> Result<Command> {
    validate_terminal_args(terminal_program, class_name)?;
    if packages.is_empty() {
        return Err(AppError::Config(
            "install package list is empty".to_string(),
        ));
    }
    for package in packages {
        validate_pacman_package(package)?;
    }

    let pacman_args = ["sudo", "pacman", "-S", "--needed"];
    build_terminal_command(terminal_program, class_name, &pacman_args, packages)
}

pub(crate) fn build_remove_terminal_command(
    terminal_program: &str,
    class_name: &str,
    package_name: &str,
) -> Result<Command> {
    validate_terminal_args(terminal_program, class_name)?;
    validate_pacman_package(package_name)?;

    let package_args = [package_name.to_string()];
    let pacman_args = ["sudo", "pacman", "-Rns"];
    build_terminal_command(terminal_program, class_name, &pacman_args, &package_args)
}

fn build_terminal_command(
    terminal_program: &str,
    class_name: &str,
    pacman_args: &[&str],
    package_args: &[String],
) -> Result<Command> {
    let mut command = Command::new(terminal_program);
    match terminal_program {
        "kitty" => {
            command.args(["--class", class_name, "-e"]);
        }
        "foot" => {
            command.args(["--app-id", class_name]);
        }
        "alacritty" => {
            command.args(["--class", class_name, "-e"]);
        }
        "wezterm" => {
            command.args(["start", "--class", class_name, "--"]);
        }
        _ => {
            return Err(AppError::Config(format!(
                "unsupported terminal: {terminal_program}"
            )));
        }
    }

    command.args(pacman_args).args(package_args);
    Ok(command)
}

fn validate_terminal_args(terminal_program: &str, class_name: &str) -> Result<()> {
    if !validate_terminal_program(terminal_program) {
        return Err(AppError::Config(format!(
            "unsupported terminal: {terminal_program}"
        )));
    }

    if !validate_terminal_class(class_name) {
        return Err(AppError::Config(format!(
            "invalid terminal class/app-id: {class_name}"
        )));
    }

    Ok(())
}

fn validate_pacman_package(package_name: &str) -> Result<()> {
    if !validate_package_name(package_name) {
        return Err(AppError::InvalidPackageName(package_name.to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    const CLASS: &str = "blackarch-pacman-runner";

    #[test]
    fn builds_kitty_install_for_one_package() {
        assert_command_args(
            build_install_terminal_command("kitty", CLASS, &["42zip".to_string()]).unwrap(),
            "kitty",
            &[
                "--class", CLASS, "-e", "sudo", "pacman", "-S", "--needed", "42zip",
            ],
        );
    }

    #[test]
    fn builds_kitty_remove() {
        assert_command_args(
            build_remove_terminal_command("kitty", CLASS, "cai").unwrap(),
            "kitty",
            &["--class", CLASS, "-e", "sudo", "pacman", "-Rns", "cai"],
        );
    }

    #[test]
    fn builds_multiple_package_install_as_separate_args() {
        let args = command_args(
            build_install_terminal_command(
                "kitty",
                CLASS,
                &["sqlmap".to_string(), "nmap".to_string()],
            )
            .unwrap(),
        );

        assert!(args.contains(&"sqlmap".to_string()));
        assert!(args.contains(&"nmap".to_string()));
        assert_eq!(args.iter().filter(|arg| arg.as_str() == "sudo").count(), 1);
    }

    #[test]
    fn builds_supported_terminal_shapes() {
        assert_command_args(
            build_install_terminal_command("foot", CLASS, &["sqlmap".to_string()]).unwrap(),
            "foot",
            &[
                "--app-id", CLASS, "sudo", "pacman", "-S", "--needed", "sqlmap",
            ],
        );
        assert_command_args(
            build_install_terminal_command("alacritty", CLASS, &["sqlmap".to_string()]).unwrap(),
            "alacritty",
            &[
                "--class", CLASS, "-e", "sudo", "pacman", "-S", "--needed", "sqlmap",
            ],
        );
        assert_command_args(
            build_install_terminal_command("wezterm", CLASS, &["sqlmap".to_string()]).unwrap(),
            "wezterm",
            &[
                "start", "--class", CLASS, "--", "sudo", "pacman", "-S", "--needed", "sqlmap",
            ],
        );
    }

    #[test]
    fn omits_forbidden_tokens() {
        let args = command_args(
            build_install_terminal_command("kitty", CLASS, &["sqlmap".to_string()]).unwrap(),
        );

        assert!(
            !args
                .iter()
                .any(|arg| matches!(arg.as_str(), "--noconfirm" | "--overwrite" | "sh" | "bash"))
        );
        assert_eq!(args.iter().filter(|arg| arg.as_str() == "sudo").count(), 1);
    }

    #[test]
    fn rejects_invalid_package_names() {
        for package_name in ["bad;name", "bad/name", "bad name"] {
            assert!(
                build_install_terminal_command("kitty", CLASS, &[package_name.to_string()])
                    .is_err()
            );
        }
    }

    #[test]
    fn rejects_unsupported_terminal() {
        assert!(build_install_terminal_command("xterm", CLASS, &["sqlmap".to_string()]).is_err());
    }

    fn assert_command_args(command: Command, program: &str, args: &[&str]) {
        assert_eq!(command.get_program().to_string_lossy(), program);
        assert_eq!(command_args(command), args);
    }

    fn command_args(command: Command) -> Vec<String> {
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().to_string())
            .collect::<Vec<_>>()
    }
}

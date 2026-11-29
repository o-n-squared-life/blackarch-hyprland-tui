<p align="center">
  <img src="assets/logo.png" alt="BlackArch Hyprland TUI" width="180">
</p>

# BlackArch Hyprland TUI

A terminal UI for browsing and managing BlackArch tools on Arch Linux. Search the package set, read details, queue installs, and launch installed tools. Installs and removals open in a separate terminal so sudo prompts stay out of the TUI.

The interface uses [ratatui](https://ratatui.rs) and [crossterm](https://github.com/crossterm-rs/crossterm). Package data comes from `pacman`.

## Features

- Browse all BlackArch tools or narrow the list to one category.
- Switch to the Installed, Favorites, and Recent views.
- Search by package name, tool name, category, or description.
- Read version, description, category, and executable names for a package.
- Queue several packages and install them with one `pacman` call.
- Install and remove through `sudo pacman` in a dedicated terminal.
- Launch installed tools in `kitty`, `foot`, `alacritty`, or `wezterm`.
- Store favorites and recent tools locally, and cache package metadata for faster startup.
- Script the same data through CLI subcommands.

## Requirements

- Arch Linux or an Arch-based distribution.
- A Rust toolchain with Cargo.
- `pacman` in `PATH`.
- The BlackArch repository configured and synchronized.
- `sudo` in `PATH` for install and remove operations.
- `kitty`, `foot`, `alacritty`, or `wezterm` for launching tools. The default is `kitty`.

## Build and run

```bash
cargo build --release
./target/release/blackarch-hyprland-tui
```

Use `cargo run` during development. Before the first session, run the environment check:

```bash
cargo run -- doctor
```

`doctor` reports whether `pacman`, `sudo`, and the configured terminal are available, whether BlackArch groups and packages are visible, and whether the cache and config directories are writable.

## CLI commands

| Command | Description |
| --- | --- |
| `doctor` | Check pacman, sudo, terminal, BlackArch data, cache, and configuration. |
| `categories` | Print BlackArch groups and categories. |
| `tools` | Print all available BlackArch tools. |
| `tools --category <name>` | Print tools from one category. |
| `search <query>` | Search packages and print JSON results. |
| `info <package>` | Print package metadata as JSON. |
| `executables <package>` | Print executable names for an installed package. |
| `run <package>` | Launch an installed package in the configured terminal. |
| `favorites` | Print favorite package names. |
| `favorite <package>` | Add a package to favorites. |
| `unfavorite <package>` | Remove a package from favorites. |
| `sync-cache` | Refresh the category and tool caches. |
| `logo-check` | Print the splash logo settings the app resolved. |

Prefix each command with `cargo run --` when running from the source tree:

```bash
cargo run -- search sqlmap
cargo run -- info sqlmap
cargo run -- tools --category blackarch-webapp
```

## TUI keys

| Key | Action |
| --- | --- |
| `Up` / `Down` | Move through tools, categories, menu items, or queued packages. |
| `Tab` | Move focus between panes, or leave search mode. |
| `/` | Enter search mode. |
| `Enter` | Open the action menu, or confirm the current modal. |
| `a` | Add or remove the selected package from the install queue. |
| `I` | Open the install queue. |
| `s` | Sync the cache and package status. |
| `d` | Refresh the selected package details. |
| `r` | Run the selected installed tool. |
| `i` | Open the install confirmation for the selected package. |
| `x` | Open the remove confirmation for the selected package. |
| `f` | Toggle favorite status. |
| `c` | Copy the selected command. |
| `?` | Show a short help line. |
| `Esc` | Clear an error, close a modal, or leave search mode. |
| `q` | Quit, or close the active menu or modal. |

Inside the install queue, `a` or `Delete` removes the highlighted package, and `Enter` opens the install confirmation. In search mode, `F5` syncs the cache.

## Configuration

The first run writes a default config file to:

```text
$XDG_CONFIG_HOME/blackarch-hypr-tui/config.toml
```

When `XDG_CONFIG_HOME` is unset, this is usually `~/.config/blackarch-hypr-tui/config.toml`.

```toml
[ui]
theme = "catppuccin-mocha"
show_icons = true

[pacman]
prefer_cache = true
sync_on_start = false
max_package_info_jobs = 8
write_method = "terminal_sudo"
auto_refresh_after_write = true

[terminal]
program = "kitty"
runner_class = "blackarch-tool-runner"
pacman_runner_class = "blackarch-pacman-runner"
hold_after_run = false

[splash]
enabled = true
logo_mode = "auto"
logo_path = "~/.config/blackarch-hypr-tui/logo.png"
ascii_logo = "default"
minimum_duration_ms = 2000
```

`terminal.program` accepts `kitty`, `foot`, `alacritty`, or `wezterm`. The runner class names become the terminal window class or app ID, which the Hyprland rules below use.

`splash.enabled` turns the startup screen on or off, `splash.logo_mode` selects the logo style, and `splash.minimum_duration_ms` sets the minimum time it stays visible.

Leave `pacman.write_method` at `terminal_sudo`. The `pkexec` option is accepted, but interactive install and remove operations fail with a message that the mode is not implemented.

`hold_after_run` is read by the TUI. The CLI `run` command returns an error when the setting is enabled.

Some keys are parsed but not wired into the interface yet: `ui.theme`, `ui.show_icons`, `pacman.sync_on_start`, `pacman.max_package_info_jobs`, `pacman.auto_refresh_after_write`, `splash.logo_path`, and `splash.ascii_logo`.

## Data locations

| Data | Location |
| --- | --- |
| Cache | `$XDG_CACHE_HOME/blackarch-hypr-tui`, usually `~/.cache/blackarch-hypr-tui` |
| Favorites and recent tools | `$XDG_DATA_HOME/blackarch-hypr-tui`, usually `~/.local/share/blackarch-hypr-tui` |
| Config | `$XDG_CONFIG_HOME/blackarch-hypr-tui` |

The cache holds `tools.json`, `categories.json`, and one detail file per package under `packages/`. User state holds `favorites.json` and `recent.json`.

## Package operations

Install uses `sudo pacman -S --needed <packages>`. Remove uses `sudo pacman -Rns <package>`. Both commands run in the configured terminal, so the sudo prompt and pacman confirmation happen outside the TUI. The app does not pass `--noconfirm` for these operations.

After the terminal command finishes, press `s` in the TUI to refresh the cache and package status.

> [!TIP]
> On Hyprland, float and center the package operation terminal with rules like these:
>
> ```ini
> windowrulev2 = float, class:^(blackarch-pacman-runner)$
> windowrulev2 = center, class:^(blackarch-pacman-runner)$
> windowrulev2 = size 1200 750, class:^(blackarch-pacman-runner)$
> ```

The app validates package names, executable names, terminal programs, and terminal class names before it builds a command.

## Development

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features
```

## Troubleshooting

Start with `cargo run -- doctor`, then check these cases:

- `sudo not found`: install sudo and make sure it is in `PATH`.
- The package terminal does not open: set `terminal.program` to an emulator that is installed.
- A sudo password prompt appears: enter it in the separate package terminal.
- No BlackArch groups or packages are found: check that the BlackArch repository is configured, then run `sudo pacman -Sy`.
- A tool does not launch: check that the package is installed and that `terminal.program` is available.

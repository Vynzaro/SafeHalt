# SafeHalt Next — Prebuilt Linux package

This package contains a ready-to-run SafeHalt Next executable, a full-screen installation wizard, a configuration template, a checksum manifest, build information, the project license, and the corresponding source code. It requires no Rust, Cargo, Python, compiler, or package manager on the user's computer. Standard Linux command-line utilities are used during installation. Ratatui and Crossterm are compiled into the executable.

## Install

1. Choose the package that matches the output of `uname -m` (`x86_64` or `aarch64`).
2. Compare the downloaded archive with its accompanying SHA-256 checksum file, obtained from the same trusted GitHub release or workflow run.
3. Extract the archive and open its directory in a terminal.
4. Run `sh install.sh` as a regular user in an interactive terminal.

The setup wizard verifies the package, presents the license in a scrollable view, lets you select the installation mode, and displays the exact paths before requesting confirmation. Declining or cancelling before confirmation leaves the installation unchanged. After personal or portable setup, press **L** to open the dashboard, or finish and launch it later.

## Installation modes and paths

| Component | Personal (defaults) | System-wide |
|---|---|---|
| Executable | `~/.local/bin/safehalt-next` | `/usr/local/bin/safehalt-next` |
| Configuration | `~/.config/safehalt/safehalt.conf` | `/usr/local/etc/safehalt/safehalt.conf` |
| Resources | `~/.local/share/safehalt/` | `/usr/local/share/safehalt/` |
| State | `~/.local/state/safehalt/` | `/var/local/safehalt/` |
| Cache | `~/.cache/safehalt/` | `/var/local/safehalt/cache/` |

Personal installation honors absolute XDG base directory values. Existing configuration is preserved. The state and cache directories are prepared for future features; this preview does not store reputation results. Separate shared-library directories are unnecessary because the terminal libraries are compiled into the executable.

For system-wide installation from a trusted and verified package, explicitly run `sudo sh install.sh --mode system`. The installer does not request elevation automatically and no privileged background service is installed. The dashboard itself should run as a regular user. Portable mode (`--mode portable`) uses the extracted package directly and creates no installation directories.

Use `sh install.sh --plan --mode personal`, `--mode system`, or `--mode portable` to inspect the corresponding paths without installing.

The wizard requests separate confirmation before replacing an existing executable. To override the personal executable directory, use `sh install.sh --dest DIRECTORY`. System-wide paths are fixed.

For automated installations, use `sh install.sh --non-interactive --accept-terms`. An unattended update must also include `--replace` to authorize replacement explicitly. Set `NO_COLOR=1` to use the monochrome palette; full-screen navigation still uses terminal control sequences.

Package checksums detect changes to the downloaded files. They do not establish publisher identity by themselves; download both the archive and checksum from a trusted source.

## Current capabilities

This experimental preview supports the interactive dashboard (`safehalt-next` or `safehalt-next ui`), `doctor`, `performance status`, `config validate`, `test`, and `--version`. It is an observation and simulation tool, not an active antivirus or protection service. No elevated privileges are required.

## Source code

The bundled source archive contains the corresponding Rust code, build and packaging files, documentation, and license. Build information identifies the source commit and target architecture.

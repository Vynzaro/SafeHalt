# SafeHalt Next — 0.4.0-alpha.4

An independent Rust foundation for SafeHalt. The original Python 0.3 implementation and its installer remain separate. This experimental preview supports observation and simulation only. It is not yet an antivirus or an active incident response service.

## Install a prebuilt Linux package

Prebuilt packages are the recommended way to use SafeHalt. GitHub Actions builds self-contained executables for Linux `x86_64` and `aarch64`, checks their runtime dependencies, and tests the packaged installation on native runners. Development artifacts are available from successful workflow runs for a limited time. Version tags prepare draft releases with both verified packages for maintainer review and publication.

Extract the archive, enter its directory, and run `sh install.sh`. The full-screen setup wizard checks the package, presents the license and scope, lets you select personal, system-wide, or portable installation, and displays the exact destination paths before asking for confirmation. Personal installation is the default and uses standard XDG locations. System-wide installation requires an explicit administrator invocation (`sudo sh install.sh --mode system`). Portable mode makes no installation changes. No Rust, Cargo, Python or compiler is required. See the [package instructions](packaging/README.md) for details.

## Terminal dashboard

Run `safehalt-next` in an interactive terminal to open the dashboard, or select it explicitly with `safehalt-next ui`. Use the arrow keys, Tab, or the mouse to navigate the sidebar. The dashboard presents all six engine statuses, diagnostic reports, passive memory measurements, configuration validation, synthetic assessments, and project information. Planned capabilities are clearly labeled. The performance view refreshes its passive sample while selected.

The installer and dashboard share a full-screen Ratatui design with Crossterm keyboard and mouse events, responsive panel layouts and a dark palette. Set `NO_COLOR=1` for a monochrome terminal interface. Direct commands remain available for scripts; output is plain when redirected. The interface requires no background service and waits for input on static pages.

## Build from source (developers)

Building from source is optional and intended for contributors. Run the following commands from this directory using a regular user account. The package declares Rust and Cargo 1.88 or later; the current CI tests use a newer toolchain. Ratatui and Crossterm are pinned in the Cargo manifest and their dependency versions are recorded in the lockfile.

```sh
cargo check --locked
cargo test --locked
cargo run --locked -- ui
cargo run --locked -- doctor
cargo run --locked -- performance status
cargo run --locked -- config validate examples/safehalt.conf
cargo run --locked -- test
```

| Command | Purpose |
|---|---|
| `ui` | Opens the interactive dashboard. |
| `doctor` | Reports available system interfaces without certifying compatibility. |
| `performance status` | Collects a passive performance snapshot without running a benchmark or changing resource usage policies. |
| `config validate` | Validates the experimental key-value configuration without writing or installing it. |
| `test` | Evaluates synthetic observations without scanning files or modifying the computer. |

The configuration validator checks the selected reputation provider, but this preview does not make API requests or write a reputation cache. It requires no `sudo`, privileged service, or enforcement mechanism. The configuration format will be reviewed before persistent settings are introduced.

## Project documentation

See the [roadmap](../docs/ROADMAP.md), [architecture](../docs/ARCHITECTURE.md), and [security model](../SECURITY_MODEL.md) for development priorities, design decisions, and current limitations.

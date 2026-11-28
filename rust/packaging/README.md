# SafeHalt Next — Prebuilt Linux package

This package contains a ready-to-run SafeHalt Next executable, a user-level installer, a checksum manifest, build information, the project license, and the corresponding source code. It requires no Rust, Cargo, Python, compiler, or package manager on the user's computer. Standard Linux command-line utilities are used during installation.

## Install

1. Choose the package that matches the output of `uname -m` (`x86_64` or `aarch64`).
2. Compare the downloaded archive with its accompanying SHA-256 checksum file, obtained from the same trusted GitHub release or workflow run.
3. Extract the archive and open its directory in a terminal.
4. Run `sh install.sh` as a regular user in an interactive terminal.

The setup wizard verifies the package, presents the license and scope, asks for your installation directory, and requests confirmation before copying the executable. Declining or cancelling before confirmation leaves the installation unchanged. The default location is `~/.local/bin/safehalt-next`. If that directory is not on your `PATH`, run the executable using its full path. After installation, select **Launch SafeHalt dashboard** to open the terminal interface or finish and launch it later. The packaged executable can also be run directly without installation.

The wizard requests separate confirmation before replacing an existing executable. To set an initial destination, use `sh install.sh --dest DIRECTORY`.

For automated installations, use `sh install.sh --non-interactive --accept-terms`. An unattended update must also include `--replace` to authorize replacement explicitly. Set `NO_COLOR=1` to disable terminal colors.

Package checksums detect changes to the downloaded files. They do not establish publisher identity by themselves; download both the archive and checksum from a trusted source.

## Current capabilities

This experimental preview supports the interactive dashboard (`safehalt-next` or `safehalt-next ui`), `doctor`, `performance status`, `config validate`, `test`, and `--version`. It is an observation and simulation tool, not an active antivirus or protection service. No elevated privileges are required.

## Source code

The bundled source archive contains the corresponding Rust code, build and packaging files, documentation, and license. Build information identifies the source commit and target architecture.

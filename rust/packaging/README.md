# SafeHalt Next — Prebuilt Linux package

This package contains a ready-to-run SafeHalt Next executable, a user-level installer, a checksum manifest, build information, the project license, and the corresponding source code. It requires no Rust, Cargo, Python, compiler, or package manager on the user's computer. Standard Linux command-line utilities are used during installation.

## Install

1. Choose the package that matches the output of `uname -m` (`x86_64` or `aarch64`).
2. Compare the downloaded archive with its accompanying SHA-256 checksum file, obtained from the same trusted GitHub release or workflow run.
3. Extract the archive and open its directory in a terminal.
4. Run `sh install.sh` as a regular user.

The installer verifies the packaged files and copies the executable to `~/.local/bin/safehalt-next`. If that directory is not on your `PATH`, run the executable using its full path. The packaged executable can also be run directly without installation.

To update an existing installation, run `sh install.sh --replace`. To install in a different user-writable directory, use `sh install.sh --dest DIRECTORY`.

Package checksums detect changes to the downloaded files. They do not establish publisher identity by themselves; download both the archive and checksum from a trusted source.

## Current capabilities

This experimental preview supports `doctor`, `performance status`, `config validate`, `test`, and `--version`. It is an observation and simulation tool, not an active antivirus or protection service. No elevated privileges are required.

## Source code

The bundled source archive contains the corresponding Rust code, build and packaging files, documentation, and license. Build information identifies the source commit and target architecture.

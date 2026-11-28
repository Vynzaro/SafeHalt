# SafeHalt Next — 0.4.0-alpha.2

An independent Rust foundation for SafeHalt. The original Python 0.3 implementation and its installer remain separate. This experimental preview supports observation and simulation only. It is not yet an antivirus or an active incident response service.

## Getting started on Linux

Run the following commands from this directory using a regular user account. The package declares Rust and Cargo 1.75 or later; the current CI tests use a newer toolchain.

```sh
cargo check --locked
cargo test --locked
cargo run --locked -- doctor
cargo run --locked -- performance status
cargo run --locked -- config validate examples/safehalt.conf
cargo run --locked -- test
```

| Command | Purpose |
|---|---|
| `doctor` | Reports available system interfaces without certifying compatibility. |
| `performance status` | Collects a passive performance snapshot without running a benchmark or changing resource usage policies. |
| `config validate` | Validates the experimental key-value configuration without writing or installing it. |
| `test` | Evaluates synthetic observations without scanning files or modifying the computer. |

The configuration validator checks the selected reputation provider, but this preview does not make API requests or write a reputation cache. It requires no `sudo`, privileged service, or enforcement mechanism. The configuration format will be reviewed before persistent settings are introduced.

## Project documentation

See the [roadmap](../docs/ROADMAP.md), [architecture](../docs/ARCHITECTURE.md), and [security model](../SECURITY_MODEL.md) for development priorities, design decisions, and current limitations.

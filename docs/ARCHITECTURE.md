# SafeHalt — Architecture

This document describes the planned architecture of SafeHalt. The `rust/` directory currently contains an independent, observation-only foundation. It does not yet implement all six engines in full.

## Engines and responsibilities

| ID | Engine | Responsibility | Current status (alpha.4) |
|---|---|---|---|
| SHC | Core | CLI and TUI, configuration, coordination, diagnostics, and authorization. | Terminal dashboard, interactive installer, CLI and configuration validation |
| SDE | Detection | Threat observations and reports, supported by evidence and an assessment of confidence. | Synthetic assessment; no scanner yet |
| SRE | Reputation | Consult external sources and maintain a limited cache of results. | Data types and freshness checks; no network client or persistent storage yet |
| SPT | Protection | Manage authorized local protection profiles. | Design only |
| SRV | Recovery | Validate and restore system state and data through authorized operations. | Design only |
| SPE | Performance | Hardware inventory, performance measurement, and adaptive resource management. | Passive inventory and measurements |

The engines are logical modules within the same application. They do not require six separate background processes. Development begins with one Cargo package; separate crates may be introduced when their responsibilities or distribution requirements justify them.

## External reputation

Reputation information comes from external providers. A process name, high resource usage, or the absence of a match cannot establish reputation on its own. A reputation check must be part of the assessment before an observation is classified as a threat. Valid cached results may be reused to avoid unnecessary requests. If a provider cannot be reached or has no record, the result is `Unavailable` or `Unknown`.

The future local cache stores only the SHA-256 hash, provider, normalized result, query date, and expiry date. It does not store file paths, file contents, application inventories, or complete threat intelligence databases. Provider credentials must be managed separately from reputation records.

Evaluate the documentation and terms of MalwareBazaar, VirusTotal, and official software sources before adopting them. A provider must meet the project's privacy requirements and expected request volume, and its terms must permit the intended use. Lookup requests and file uploads are separate operations. Automatic file uploads are excluded.

## Performance

Keep passive observation, stress testing, and threat assessment separate. High CPU, RAM, disk, or network usage alone is insufficient evidence of malware. Testing should include legitimate software such as Lutris, Prism Launcher, Chrome, Wine, and games.

Calibration must adapt to the individual computer instead of relying on universal resource limits. Establish a baseline without SafeHalt, then measure idle conditions, regular use, and competing application workloads. Consider available capacity, resource pressure, temperature, and battery status. Any future active hardware tests must be optional, bounded, and progressive. Components that are absent or cannot be measured should be skipped or reported as unavailable. Unused capacity does not justify saturating the computer.

## Dependency strategy

The initial Cargo package used only the Rust standard library. Alpha.4 introduces Ratatui and Crossterm for the terminal interface, pinned with a Cargo lockfile. Evaluate `clap`, `serde`, `toml`, `tracing`, `sysinfo`, `yara-x`, `reqwest` with `rustls`, and `redb` as specific needs arise. C and C++ integrations, such as ClamAV or hwloc, are optional. Review the security, licensing, and resource requirements of native code before introducing it.

## Distribution and installation

Every supported release must include verified, prebuilt Linux packages. End users should not need a compiler, language runtime, or development package manager to install SafeHalt. Build tools and components that can be bundled are resolved during the build. Where a future optional system integration requires software that cannot be bundled, the installer must identify the necessary dependency, handle it during setup through the supported distribution's package manager with the user's authorization, and clearly report unavailable features. Starting SafeHalt must not silently install software or request a development toolchain.

The current Rust preview uses static Linux executables for `x86_64` and `aarch64`. Each package must pass native tests, a check for dynamic library dependencies, archive checksum verification, and an installation test. Include the license, corresponding source code, and build information with each binary package.

The release workflow verifies the entire package set. A version tag matching the Cargo package version can then prepare a draft GitHub release with both archives and their SHA-256 checksums. A maintainer reviews and publishes the draft; failed or incomplete package builds cannot reach this step.

## Terminal experience

The `0.4.0-alpha.4` interface uses Ratatui and Crossterm for a full-screen dashboard and installation wizard. A minimal shell entry point verifies the package and owns the installation path plan and copying operations. The Rust interface displays the plan before confirmation, shares a consistent palette, supports keyboard and mouse navigation, and restores the terminal on exit. Static pages wait for input; the selected performance page refreshes passive measurements every two seconds. Direct commands retain plain output for scripts and automated tests.

Personal installation follows the XDG base directory specification. Explicitly authorized system installation follows the FHS local hierarchy, and portable execution makes no installation changes. Existing configuration is preserved across updates. The current libraries are compiled into the executable, so no independent runtime library installation is necessary. Future indispensable external dependencies must be resolved during setup rather than when the dashboard starts.

## Protection and recovery

Protection profiles are separate from detection reports. A threat report alone does not execute protection operations. Changes to the system or its data require the owner's explicit authorization, a defined scope, and a verified recovery process. The repository's security policy excludes remote activation, covert execution, irreversible deletion, and encryption-key destruction.

## Testing

Every new module must define its expected behavior, failure conditions, invariants, and evidence of correct operation. The implementation must preserve the separation between analysis and operations that change system state. A reputation service failure, high resource usage, or an isolated observation cannot justify a disruptive response.

# SafeHalt — Roadmap

**Status:** Development plan, November 28, 2026. Each milestone depends on verified results rather than a fixed release date. The existing Python version remains available while the independent Rust implementation is developed and tested.

## Vision

SafeHalt is an open-source endpoint security platform for Linux. It aims to provide adaptive resource management, external reputation checks, clear threat assessments, and authorized, recoverable protection.

Rust is the primary language. C and C++ may be used where a mature dependency, a native system interface, or a measurable performance improvement justifies their use.

## Milestones

| Milestone | Deliverables | Completion criteria |
|---|---|---|
| 0.4 Foundation | Independent Rust implementation, passive system inventory, configuration validation, simulation, CI, prebuilt packages, architecture and security model. | Successful compilation, unit and integration tests, verified package installation, review of scope, and basic compatibility checks. |
| 0.5 Performance | Hardware-specific calibration, resource measurements, workload budgets and optional, controlled diagnostics. | Compare a baseline without SafeHalt against idle, normal and controlled workloads; document performance impact and limitations. |
| 0.6 Detection | User-requested file scanning, integrity checks and explainable findings; evaluate YARA-X and other analysis engines. | Test with harmless data and legitimate software, measure false positives, and avoid executing malware samples. |
| 0.7 Reputation | Adapters for approved external sources, normalized results, a minimal cache, request limits and availability handling. | Verify API terms, respect quotas, exclude automatic file uploads, and test network failures with simulated responses. |
| 0.8 Protection & Recovery | Policy design and review, explicit authorization, reversible recovery and controlled testing. | Preserve system availability and data integrity; verify recovery before enabling authorized changes. |
| 0.9 Integration | Engine integration, Linux distribution testing, packaging, documentation and dependency review. | Publish the Linux compatibility matrix, verify installation and removal, and review failures and regressions. |
| 1.0 Stable | First stable, documented release. | Complete a security review, publish compatibility and limitations, demonstrate reliability, and establish an update policy. |

## Initial backlog

| ID | Priority | Engine | Task | Status |
|---|---|---|---|---|
| SH-01 | P0 | SHC | Separate the Rust preview from the Python installer. | Implemented |
| SH-02 | P0 | SHC | Establish automated build and quality checks. | CI passed on Ubuntu; broader compatibility remains unverified |
| SH-03 | P0 | SHC / SRV | Document scope, trust boundaries, and recovery requirements. | Initial design included |
| SH-04 | P0 | SPE | Provide passive inventory and initial metrics without universal thresholds. | Implemented; calibration pending |
| SH-05 | P1 | SDE / SRE | Model evidence, unknown reputation, and conflicting results. | Synthetic simulation included |
| SH-06 | P1 | SRE | Review provider terms, privacy, quotas, and coverage before integrating lookups. | Pending |
| SH-07 | P1 | SPE | Measure resource usage on modest hardware under different workloads. | Pending |
| SH-08 | P1 | SDE | Evaluate local engines with harmless files and legitimate software. | Pending |
| SH-09 | P1 | SRV / SPT | Validate recovery and authorization requirements before enabling real operations. | Pending |
| SH-10 | P1 | SHC | Develop an interactive CLI/TUI dashboard and terminal installation wizard. | Full-screen Ratatui interface and personal/system/portable installation in alpha.4; additional languages and removal workflow remain planned |
| SH-11 | P0 | SHC | Build self-contained native Linux packages with a user-level installer and corresponding source. | Packages and installation verified on native x86_64 and aarch64 runners |

These IDs are planning references, not GitHub issue numbers. Create issues for individual deliverables and milestones as each phase is approved, avoiding duplicate work.

## Compatibility and performance measurement

Begin testing with Fedora, Ubuntu, Debian, and Arch Linux. Document the actual hardware and detected capabilities, and expand the compatibility matrix only when new results have been verified. A distribution name alone does not establish compatibility.

Measure startup time, memory usage, CPU usage, disk I/O, latency, network activity, stability, and false positives. Compare equivalent workloads with and without SafeHalt. Do not promise universal resource limits without measured evidence.

## Contribution principles

- Initial testing uses synthetic data, legitimate software, and isolated environments.
- Protect `main` through review and automated checks before merging changes.
- Each release must identify implemented, experimental, and planned features.
- Each release must provide tested, prebuilt packages for its supported architectures. Building from source remains an optional contributor workflow.
- A matching version tag prepares a draft GitHub release only after both packages pass verification. Publishing that draft remains a separate review step.
- Maintain the GPL-3.0-or-later license and review the license terms and notices of each dependency.
- Follow the boundaries defined in [SECURITY.md](../SECURITY.md).

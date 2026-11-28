# Security model / modelo de seguridad

SafeHalt is a local security project for an authorized Linux workstation owner. This document distinguishes the legacy Python tool from the independent experimental Rust foundation. The legacy README describes its existing features; this document is not a fresh audit or a guarantee that any real protection or recovery works on a given system.

## Trust and scope

- The owner authorizes operations and decides which resources are in scope.
- The system must report unverified or unavailable capabilities rather than claiming success.
- Detection and reputation results are evidence for review, not authorization and not proof of safety.
- Explicitly distinguish a test or simulation from a real operation.
- Recovery and preservation of data integrity take precedence over convenience.
- Do not send file contents or personal paths to reputation providers automatically.
- No irreversible deletion, disk wipe, destruction of encryption keys, remote activation, or covert execution. See [SECURITY.md](SECURITY.md).

## Experimental Rust preview (0.4.0-alpha.2)

This package performs read-only system inventory, passive resource snapshots, config validation and synthetic assessment. It does not install privileged services, inspect real files for malware, contact an external provider, persist reputation or execute protection profiles. Test using an ordinary user account. It is not a substitute for established endpoint protection or full-disk encryption.

## Reporting

Follow the [security reporting policy](SECURITY.md). Do not include authentication secrets, personal filenames or sensitive user data in public reports. A claimed capability must have tests and documented limitations before it is offered as a supported feature.

## Español

SafeHalt está orientado al propietario autorizado del equipo. Este documento establece límites de confianza y alcance, no acredita la eficacia de la implementación histórica en Python. El prototipo Rust de observación no modifica el sistema, realiza consultas externas ni ejecuta acciones de protección. Una reputación desconocida no equivale a malware y una alerta no sustituye la autorización del propietario. La recuperación deberá comprobarse antes de permitir operaciones que cambien el estado real del equipo.

# SafeHalt Next — 0.4.0-alpha.2

An independent Rust foundation for SafeHalt. The legacy Python 0.3 source and its installer are separate and unchanged. This preview is observation-only: it is not an antivirus, an active incident-response service, or a replacement for the legacy release.

## Try it (ordinary user, Linux)

From this directory, with Rust and Cargo 1.75 or later:

```sh
cargo check --locked
cargo test --locked
cargo run --locked -- doctor
cargo run --locked -- performance status
cargo run --locked -- config validate examples/safehalt.conf
cargo run --locked -- test
```

`doctor` inventories readable system interfaces; it does not certify compatibility.
`performance status` reports a passive snapshot, not a benchmark or an adaptive controller.
`config validate` checks a deliberately small key-value format; it does not install or write configuration.
`test` evaluates synthetic observations, never scans files or modifies the machine.

The reputation provider preference is validated but no API requests are made. No reputation cache is written in this alpha. No privileged service, enforcement, or destructive operations are present.

## Español

Esta versión preliminar constituye la base independiente en Rust del proyecto SafeHalt. Conserva el código Python existente y utiliza un binario separado (`safehalt-next`). No requiere `sudo` para los comandos de esta etapa.

Los cuatro comandos anteriores realizan diagnóstico, lectura de métricas, validación de configuración y simulación de evaluaciones. El formato de configuración es experimental; se revisará antes de instalar configuraciones persistentes.

Consulta [la hoja de ruta](../docs/ROADMAP.md), [la arquitectura](../docs/ARCHITECTURE.md) y [el modelo de seguridad](../SECURITY_MODEL.md) para conocer las limitaciones y decisiones pendientes.

# SafeHalt — Security Model

SafeHalt is a local security project intended for authorized Linux workstation owners. This document defines the project's security scope and trust boundaries. The original Python implementation and the independent experimental Rust foundation have different capabilities. The original README describes the Python implementation, but this document does not constitute a new audit or guarantee the effectiveness of its protection or recovery features on a particular system.

## Trust and scope

- The owner authorizes operations and defines which resources are within scope.
- The system must clearly report capabilities that are unavailable or have not been verified.
- Detection and reputation results provide evidence for review. They do not grant authorization or establish that a file is safe. Unknown reputation does not indicate malware.
- Tests and simulations must be clearly distinguished from real operations.
- Data integrity and recovery take priority. Verify recovery before enabling operations that change system state.
- Do not send file contents or personal paths to reputation providers automatically.
- No irreversible deletion, disk wipe, destruction of encryption keys, remote activation, or covert execution. See [SECURITY.md](SECURITY.md).

## Experimental Rust preview (0.4.0-alpha.4)

This package provides read-only system inventory, passive resource measurements, configuration validation, and synthetic assessments. It does not install privileged services, scan real files for malware, contact external providers, store reputation results, or execute protection profiles. The installer supports personal and portable modes under a regular account and a system-wide mode only through explicit administrator authorization. No automatic elevation occurs. The dashboard remains a regular-user application. It does not replace established endpoint protection or full-disk encryption.

## Reporting

Follow the [security reporting policy](SECURITY.md). Do not include credentials, personal file names, or sensitive user data in public reports. A feature must have tests, supporting evidence, and documented limitations before it is presented as a supported capability.

# Security Policy

## Supported Versions

Security fixes are provided for the latest official release series.

| Version | Supported |
| --- | --- |
| `>= 0.5.0` | Yes |
| `< 0.5.0` | No |

## Reporting a Vulnerability

Please **do not** report security vulnerabilities through public GitHub issues.

Use GitHub Private Vulnerability Reporting instead:
[Report a vulnerability](https://github.com/sobhanrajabi31/NeTracker/security/advisories/new)

Include as much of the following as possible:
- Affected version (`NeTracker --version`) and operating system
- Component involved (auto-updater, IPC, Focus Mode / WFP, ETW, or UI)
- Steps to reproduce or a minimal proof of concept
- Potential impact

## Security Model

- **Signed releases:** Every release publishes `SHA256SUMS.txt` and an Ed25519 signature (`SHA256SUMS.txt.sig`) verified against the compiled public key (`93349dff14af6df1c60a88e0979879e513654e05cb41433feb15c613e16e79b3`) before parsing checksums.
- **Transport & integrity:** HTTPS-only with strict GitHub host allowlisting, redirect re-validation, size caps, and constant-time SHA-256 verification.
- **Local IPC:** Per-user Windows Named Pipe (`SY`/`BA`/`IU` SDDL) or `0600` Unix Domain Socket. No fixed TCP port is opened.
- **Token handoff:** The 128-bit `exit_for_update` token is passed over piped `stdin` (`--token-stdin`), never via CLI arguments.
- **Rollback protection:** `lock_rollback` and `min_rollback_version` are compiled into both binaries (no user-editable lock file on disk).
- **Focus Mode safety:** Uses `FWPM_SESSION_FLAG_DYNAMIC` and RAM-only `ActiveStore` QoS policies so network rules revert automatically on exit or crash.

## Out of Scope

- Gatekeeper / SmartScreen warnings caused by ad-hoc signed or unsigned community builds.
- Standard OS permission prompts required for ETW/WFP (Windows) or packet-capture capabilities (Linux `nethogs`).

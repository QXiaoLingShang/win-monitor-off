# Changelog

This file records notable project updates.

## Unreleased

### v2.0.0-alpha.1

- Added a standalone Windows executable that waits for display-off notifications and exits on wake or cancellation.
- Added per-source recovery, an independent watchdog and compatibility with v1.0.2 recovery records.
- Added native tests and Windows CI artifact creation, checksums and version-matched tag releases.
- Built the Windows x64 preview locally and passed all five Rust unit tests. Hardware behavior and the release workflow still need verification.

### Legacy scripts

- Cancel the initial idle wait on input and avoid overwriting changed AC or DC values during recovery.
- Added a mock-only test mode that needs neither C# compilation nor live power queries.

## 2026-10-14

### v1.0.2

- Unified the executable and batch entry point around the same PowerShell implementation, with improved recovery-record validation.
- Updated the complete Windows package and bilingual usage guidance for the current release.

### Documentation

- Reworked the Chinese and English README introductions to explain the laptop and external-monitor use case, the tradeoff between turning off the screens and keeping background work running, and how the utility handles it.
- Organized both READMEs into matching sections for installation, usage, limitations, development, project structure, documentation, and licensing.
- Moved development and contribution guides into `docs/` and kept the project's documentation guides in English.
- Aligned documented behavior, requirements, package instructions, and project layout with the current implementation.
- Reworked the README guidance around portable use, practical power notes, and contributor instructions.

# Contributing

Keep the English and Simplified Chinese READMEs aligned. Record behavior changes in [CHANGELOG.md](CHANGELOG.md). Use Simplified Chinese for new code comments as described in [AGENTS.md](../AGENTS.md). Save PowerShell scripts with a UTF-8 BOM for Windows PowerShell 5.1.

## Low-storage checks

These commands do not build the executable or invoke real power commands. Cargo needs cached dependencies for offline resolution.

```powershell
rustfmt --edition 2021 --check src/main.rs
cargo metadata --offline --locked --format-version 1 | Out-Null
powershell -NoProfile -ExecutionPolicy Bypass -File .\tests\check.ps1 -MockOnly
pwsh -NoProfile -File .\tests\check.ps1 -MockOnly
git diff --check
```

These checks cannot verify Rust types, linking, Windows messages or monitor firmware. CI builds and tests the native utility on Windows. See [DEVELOPMENT.md](DEVELOPMENT.md) for build and hardware checks.

Report the Windows version, power source, launch command, observed behavior, whether the timeouts were restored and relevant error messages. Keep generated binaries out of Git.

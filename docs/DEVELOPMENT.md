# Development

## Native v2

The Rust executable uses windows-sys for Windows APIs and Serde for the recovery record. Double-clicking starts a single session. `-Restore` and its alias `--restore` only recover saved timeouts. Invalid arguments exit before changing any settings.

The session creates a hidden window to receive [display notifications](https://learn.microsoft.com/en-us/windows/win32/power/power-setting-guids) and keyboard or mouse activity. It requests [continued system operation](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-powersetrequest) while Windows turns off the displays through its normal idle policy. The program does not inspect keystrokes.

The first display notification may report the current on state. Only a subsequent on notification after display-off ends a session. Input or suspend ends it at any point. If Windows does not confirm display-off within ten seconds, the program restores the timeouts and reports the failure.

### Source files

- [main.rs](../src/main.rs) handles launch arguments, error dialogs and the single-instance lock.
- [session.rs](../src/session.rs) controls when to restore the display timeout and when to exit.
- [window.rs](../src/window.rs) receives display, suspend and keyboard or mouse notifications.
- [power.rs](../src/power.rs) reads and updates the power plan and holds the system awake request.
- [recovery.rs](../src/recovery.rs) saves the original settings and handles recovery after a crash.

### Recovery

1. Acquire the session and legacy mutexes. Under a separate transaction mutex, retry any saved recovery before starting. Both native and script versions use `%LOCALAPPDATA%\win-monitor-off\display-timeout.json`.
2. Read the active scheme GUID and both VIDEOIDLE values. Flush a temporary JSON file and rename it in the same directory. Start a copy of this executable with the internal `--watchdog` argument before changing timeouts.
3. Recheck the active scheme and original values before writing one second. Only apply a scheme if it is still active. A concurrent change between checking and writing is still possible because Windows exposes separate calls.
4. On confirmation, timeout or cancellation, restore each value still set to one second. Leave other values unchanged. Retain the journal on error. Release the transaction lock before waiting for wake.
5. The watchdog waits for the transaction lock and retries recovery if a record remains, including on abandoned ownership. It cannot recover while a hung parent still holds the lock. If both processes terminate, the next session or `--restore` retries. A record without a scheme GUID requires explicit legacy recovery on the intended plan.

### Build and release

Use stable Rust with the Windows MSVC target and Visual Studio C++ build tools. [Low-storage checks](CONTRIBUTING.md) skip compilation. The release build links the MSVC runtime statically so users can run the EXE without installing the Visual C++ Redistributable.

```powershell
cargo fmt --all --check
$env:RUSTFLAGS = '-C target-feature=+crt-static'
cargo test --locked
cargo build --release --locked
```

The standalone executable is `target/release/monitor_off.exe`. The Check workflow runs on pull requests, pushes to main, manual dispatch and v2 tags. It uploads the x64 executable and a SHA-256 checksum. A pushed v2 tag matching the Cargo version also creates a GitHub Release after checks pass. Versions containing a hyphen are prereleases.

### Manual verification

Use a noncritical interactive session on AC power. Record the active plan and both timeouts first. Keep the display power button accessible.

- Confirm input before display-off cancels promptly. Check ordinary wake, duplicate launches and a display-blocking application. Verify that the ten-second confirmation limit releases the power request.
- Verify both timeouts after success, cancellation, power plan switching and changing one value during recovery. Test a zero timeout as well.
- On a test machine, stop just the main process during the short temporary interval and verify watchdog recovery. Test restart recovery separately. Keep a copy of the initial settings.
- Check Modern Standby and battery behavior separately.

## Legacy script path

`monitor_off.bat` and `monitor_off.ps1` start `src/MonitorOff.ps1`. This version still uses powercfg, a cancellable 5.5-second wait and input polling. The optional C launcher depends on adjacent scripts. On Windows with PowerShell 7 and clang or gcc, `pwsh -NoProfile -File .\scripts\package.ps1` builds the legacy folder in `dist/`. Its executable has the same name as the native binary. Keep the directories separate.

The full legacy checks run `tests/check.ps1` in Windows PowerShell 5.1 and PowerShell 7, compile C# declarations and read the active scheme. Writes are mocked. Use `-MockOnly` to skip compilation and live queries.

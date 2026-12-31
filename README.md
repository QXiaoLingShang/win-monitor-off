<h1 align="center">win-monitor-off</h1>

<p align="center">
  English · <a href="README.zh-CN.md">简体中文</a>
</p>

Have you ever been running a long task on a laptop connected to an external monitor and wanted to turn off the screens so the light would not disturb others, only to realize that closing the lid may put the computer to sleep while turning off only the external monitor leaves the laptop's built-in display on?

With `win-monitor-off`, you can turn off both screens and ask Windows to keep the laptop awake while a download or render finishes. When you’re ready to get back to work, move the mouse or press a key. The screens wake up and the program exits.

## Usage

[Download monitor_off.exe](https://github.com/QXiaoLingShang/win-monitor-off/releases/download/v2.0.0-alpha.1/monitor_off.exe) · [v2.0.0-alpha.1 preview](https://github.com/QXiaoLingShang/win-monitor-off/releases/tag/v2.0.0-alpha.1) · Windows 10 / 11 (x64)

The EXE is the only file you need. No installation or PowerShell is required.

1. Double-click `monitor_off.exe`. It runs in the background without opening a window.
2. Give Windows a few seconds to turn off the displays. Moving the mouse or pressing a key during this time cancels the request and closes the program.
3. Move the mouse or press any key when you want to wake the displays.

If you prefer the [stable v1.0.2 release](https://github.com/QXiaoLingShang/win-monitor-off/releases/tag/v1.0.2), download the complete archive, extract it and double-click `monitor_off.bat`. This version requires PowerShell. Keep the extracted files together.

## Common questions

- **Screens still on?** Try pausing video playback or stopping screen sharing. Both can keep the displays awake. Your account also needs permission to change the active power plan.
- **Can I close the lid?** Check what Windows does when you close it. If closing the lid puts the laptop to sleep, leave it open so your tasks can keep running.
- **Running a task overnight?** Plug the laptop in. On a Modern Standby laptop running on battery, Windows may stop honoring the request to stay awake five minutes after the configured sleep timeout.

## How do I restore my display timeout?

Normally, this happens automatically. The program briefly sets the display timeout to one second and restores your usual setting as soon as Windows reports that the displays are off. If Windows doesn't confirm within ten seconds, the program restores the timeout and shows an error.

If the program exits unexpectedly, a second process tries to restore the timeout. If your screens still turn off after just a few seconds, open a terminal in the folder containing `monitor_off.exe` and run the following command. It restores the settings without starting another session.

```powershell
.\monitor_off.exe -Restore
```

## For contributors

Version 2 is written in Rust. The [development guide](docs/DEVELOPMENT.md) explains how it works and how to build it on Windows. For testing instructions, see [Contributing](docs/CONTRIBUTING.md). The [changelog](docs/CHANGELOG.md) lists changes by version.

## License

This project is licensed under the [MIT License](LICENSE).

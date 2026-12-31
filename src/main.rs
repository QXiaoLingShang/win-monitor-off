//! 双击启动熄屏会话。正常运行时不显示窗口，只有遇到错误才提示用户。
#![windows_subsystem = "windows"]

mod power;
mod recovery;
mod session;
mod window;

use std::{env, process::ExitCode, ptr::null_mut};
use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};

type Result<T> = std::result::Result<T, String>;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn last_error(action: &str) -> String {
    format!("{action}：{}", std::io::Error::last_os_error())
}

#[derive(Debug, PartialEq)]
enum Mode {
    Start,
    Restore,
    Watchdog,
}

fn parse(args: &[&str]) -> Option<Mode> {
    match args {
        [] => Some(Mode::Start),
        [arg] if arg.eq_ignore_ascii_case("-restore") || *arg == "--restore" => Some(Mode::Restore),
        ["--watchdog"] => Some(Mode::Watchdog),
        _ => None,
    }
}

fn run(mode: Mode) -> Result<()> {
    // 看护进程只等待恢复锁。主进程持有会话锁，正常熄屏后还要等待键鼠唤醒。
    if mode == Mode::Watchdog {
        return recovery::watchdog();
    }
    let _session = power::Lock::acquire(r"Global\win-monitor-off-session-v2", 0)?;
    let _legacy = power::Lock::acquire(r"Local\win-monitor-off", 0)?;
    if mode == Mode::Restore {
        recovery::restore()
    } else {
        session::run()
    }
}

fn main() -> ExitCode {
    let args = env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    let (message, code) = match parse(&args) {
        None => (
            "双击 monitor_off.exe 即可熄屏。仅恢复电源设置请使用 monitor_off.exe -Restore。".into(),
            2,
        ),
        Some(mode) => {
            let silent = mode == Mode::Watchdog;
            match run(mode) {
                Ok(()) => return ExitCode::SUCCESS,
                Err(_) if silent => return ExitCode::FAILURE,
                Err(error) => (error, 1),
            }
        }
    };
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(&message).as_ptr(),
            wide("win-monitor-off").as_ptr(),
            MB_ICONERROR,
        );
    }
    ExitCode::from(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_empty_arguments_start_a_session() {
        assert_eq!(parse(&[]), Some(Mode::Start));
        assert_eq!(parse(&["-Restore"]), Some(Mode::Restore));
        assert_eq!(parse(&["--restore"]), Some(Mode::Restore));
        assert_eq!(parse(&["--watchdog"]), Some(Mode::Watchdog));
        assert_eq!(parse(&["--unknown"]), None);
        assert_eq!(parse(&["-Restore", "extra"]), None);
    }
}

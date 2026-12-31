//! 通过隐藏的顶层窗口接收系统电源通知。只处理输入事件，不读取按键内容。
use crate::{last_error, power::guid_value, wide, Result};
use std::{
    mem::size_of,
    ptr::{null, null_mut},
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{
        LibraryLoader::GetModuleHandleW, Power::*, SystemServices::GUID_CONSOLE_DISPLAY_STATE,
    },
    UI::{
        Input::{
            KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
            RegisterRawInputDevices, RAWINPUTDEVICE, RIDEV_INPUTSINK,
        },
        WindowsAndMessaging::*,
    },
};

const POWER: u32 = WM_APP + 1;
const STOP: u32 = WM_APP + 2;

unsafe extern "system" fn callback(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_POWERBROADCAST => {
            match w as u32 {
                PBT_POWERSETTINGCHANGE if l != 0 => {
                    let setting = &*(l as *const POWERBROADCAST_SETTING);
                    if setting.DataLength == 4
                        && guid_value(setting.PowerSetting)
                            == guid_value(GUID_CONSOLE_DISPLAY_STATE)
                    {
                        // 仅 0 和 1 表示关闭与点亮。昏暗状态不作为熄屏确认。
                        let state = setting.Data[0];
                        if state <= 1 {
                            PostMessageW(hwnd, POWER, state as usize, 0);
                        }
                    }
                }
                PBT_APMSUSPEND | PBT_APMRESUMEAUTOMATIC => {
                    PostMessageW(hwnd, STOP, 0, 0);
                }
                _ => {}
            }
            return 1;
        }
        WM_CLOSE => {
            PostQuitMessage(0);
            return 0;
        }
        WM_ENDSESSION if w != 0 => {
            PostQuitMessage(0);
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w, l)
}

#[derive(Debug, PartialEq)]
pub enum Event {
    Off,
    On,
    Input,
    Suspend,
    Timeout,
    Quit,
}

pub struct Window {
    hwnd: HWND,
    notification: HPOWERNOTIFY,
}

impl Window {
    pub fn new() -> Result<Self> {
        unsafe {
            let class = wide("WinMonitorOffV2");
            let instance = GetModuleHandleW(null());
            let wc = WNDCLASSW {
                hInstance: instance,
                lpszClassName: class.as_ptr(),
                lpfnWndProc: Some(callback),
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 {
                return Err(last_error("注册消息窗口失败"));
            }
            let hwnd = CreateWindowExW(
                0,
                class.as_ptr(),
                class.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return Err(last_error("创建消息窗口失败"));
            }
            let mut window = Self {
                hwnd,
                notification: 0,
            };
            let devices = [2, 6].map(|usage| RAWINPUTDEVICE {
                usUsagePage: 1,
                usUsage: usage,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            });
            if RegisterRawInputDevices(devices.as_ptr(), 2, size_of::<RAWINPUTDEVICE>() as u32) == 0
            {
                return Err(last_error("注册键鼠输入通知失败"));
            }
            window.notification = RegisterPowerSettingNotification(
                hwnd,
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            );
            if window.notification == 0 {
                return Err(last_error("注册显示状态通知失败"));
            }
            Ok(window)
        }
    }

    pub fn next(&self, deadline: Option<Instant>) -> Result<Event> {
        unsafe {
            loop {
                let timeout = match deadline {
                    Some(end) => {
                        let left = end.saturating_duration_since(Instant::now());
                        if left.is_zero() {
                            return Ok(Event::Timeout);
                        }
                        left.as_millis().clamp(1, u32::MAX as u128 - 1) as u32
                    }
                    None => u32::MAX,
                };
                match MsgWaitForMultipleObjectsEx(
                    0,
                    null(),
                    timeout,
                    QS_ALLINPUT,
                    MWMO_INPUTAVAILABLE,
                ) {
                    WAIT_TIMEOUT => continue,
                    WAIT_FAILED => return Err(last_error("等待系统消息失败")),
                    _ => {}
                }
                let mut msg = MSG::default();
                if PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) == 0 {
                    continue;
                }
                match msg.message {
                    WM_QUIT => return Ok(Event::Quit),
                    POWER => {
                        return Ok(if msg.wParam == 0 {
                            Event::Off
                        } else {
                            Event::On
                        })
                    }
                    STOP => return Ok(Event::Suspend),
                    _ => {
                        DispatchMessageW(&msg);
                    }
                }
                if msg.message == WM_INPUT {
                    return Ok(Event::Input);
                }
            }
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            if self.notification != 0 {
                UnregisterPowerSettingNotification(self.notification);
            }
            DestroyWindow(self.hwnd);
        }
    }
}

pub fn last_input() -> Result<u32> {
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if unsafe { GetLastInputInfo(&mut info) } == 0 {
        return Err(last_error("读取输入时间失败"));
    }
    Ok(info.dwTime)
}

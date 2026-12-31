//! 封装电源方案和保持运行请求。电源 API 直接返回错误码。
use crate::{last_error, wide, Result};
use std::ptr::{null, null_mut};
use windows_sys::{
    core::GUID,
    Win32::{
        Foundation::*,
        System::{
            Power::*,
            SystemServices::{GUID_VIDEO_POWERDOWN_TIMEOUT, GUID_VIDEO_SUBGROUP},
            Threading::*,
        },
    },
};

fn check(status: u32, action: &str) -> Result<()> {
    if status == 0 {
        Ok(())
    } else {
        Err(format!(
            "{action}：{}",
            std::io::Error::from_raw_os_error(status as i32)
        ))
    }
}

pub fn guid_value(g: GUID) -> u128 {
    ((g.data1 as u128) << 96)
        | ((g.data2 as u128) << 80)
        | ((g.data3 as u128) << 64)
        | u64::from_be_bytes(g.data4) as u128
}

pub fn active() -> Result<u128> {
    unsafe {
        let mut ptr = null_mut();
        check(
            PowerGetActiveScheme(null_mut(), &mut ptr),
            "读取活动电源方案失败",
        )?;
        if ptr.is_null() {
            return Err("电源方案为空".into());
        }
        let id = guid_value(*ptr);
        LocalFree(ptr.cast());
        Ok(id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Ac,
    Dc,
}

pub fn read(id: u128, source: Source) -> Result<u32> {
    let mut value = 0;
    let read = match source {
        Source::Ac => PowerReadACValueIndex,
        Source::Dc => PowerReadDCValueIndex,
    };
    unsafe {
        check(
            read(
                null_mut(),
                &GUID::from_u128(id),
                &GUID_VIDEO_SUBGROUP,
                &GUID_VIDEO_POWERDOWN_TIMEOUT,
                &mut value,
            ),
            "读取显示超时失败",
        )?;
    }
    Ok(value)
}

pub fn write(id: u128, source: Source, value: u32) -> Result<()> {
    let write = match source {
        Source::Ac => PowerWriteACValueIndex,
        Source::Dc => PowerWriteDCValueIndex,
    };
    unsafe {
        check(
            write(
                null_mut(),
                &GUID::from_u128(id),
                &GUID_VIDEO_SUBGROUP,
                &GUID_VIDEO_POWERDOWN_TIMEOUT,
                value,
            ),
            "写入显示超时失败",
        )
    }
}

pub fn apply(id: u128) -> Result<bool> {
    if active()? != id {
        return Ok(false);
    }
    unsafe {
        check(
            PowerSetActiveScheme(null_mut(), &GUID::from_u128(id)),
            "应用电源方案失败",
        )?;
    }
    Ok(true)
}

pub struct Awake(HANDLE);
impl Awake {
    pub fn request() -> Result<Self> {
        let mut reason = wide("win-monitor-off：熄屏时保持后台任务运行");
        let context = REASON_CONTEXT {
            Version: 0,
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 {
                SimpleReasonString: reason.as_mut_ptr(),
            },
        };
        unsafe {
            let h = PowerCreateRequest(&context);
            if h.is_null() || h == INVALID_HANDLE_VALUE {
                return Err(last_error("创建电源请求失败"));
            }
            if PowerSetRequest(h, PowerRequestSystemRequired) == 0 {
                let err = last_error("保持运行请求失败");
                CloseHandle(h);
                return Err(err);
            }
            Ok(Self(h))
        }
    }
}
impl Drop for Awake {
    fn drop(&mut self) {
        unsafe {
            PowerClearRequest(self.0, PowerRequestSystemRequired);
            CloseHandle(self.0);
        }
    }
}

pub struct Lock(HANDLE);
impl Lock {
    pub fn acquire(name: &str, timeout: u32) -> Result<Self> {
        unsafe {
            let handle = CreateMutexW(null(), 0, wide(name).as_ptr());
            if handle.is_null() {
                return Err(last_error("创建互斥锁失败"));
            }
            match WaitForSingleObject(handle, timeout) {
                WAIT_OBJECT_0 | WAIT_ABANDONED => Ok(Self(handle)),
                status => {
                    let err = if status == WAIT_TIMEOUT {
                        "另一个会话正在运行，请稍后重试".into()
                    } else {
                        last_error("获取互斥锁失败")
                    };
                    CloseHandle(handle);
                    Err(err)
                }
            }
        }
    }
}
impl Drop for Lock {
    fn drop(&mut self) {
        unsafe {
            ReleaseMutex(self.0);
            CloseHandle(self.0);
        }
    }
}

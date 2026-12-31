//! 在写入前持久化原值。看护进程只在主进程释放互斥锁或异常退出后接管。
use crate::{
    power::{self, Lock, Source},
    Result,
};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

const TRANSACTION: &str = r"Global\win-monitor-off-timeout-v2";
const TEMPORARY: u32 = 1;

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    #[serde(rename = "Scheme")]
    scheme: String,
    #[serde(rename = "AC")]
    ac: u32,
    #[serde(rename = "DC")]
    dc: u32,
}

fn format_id(id: u128) -> String {
    let s = format!("{id:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &s[..8],
        &s[8..12],
        &s[12..16],
        &s[16..20],
        &s[20..]
    )
}

fn parse_id(s: &str) -> Result<u128> {
    let invalid = "恢复记录中的方案 GUID 无效";
    if s.len() != 36
        || !s.bytes().enumerate().all(|(i, b)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        return Err(invalid.into());
    }
    u128::from_str_radix(&s.replace('-', ""), 16).map_err(|_| invalid.into())
}

fn path() -> Result<PathBuf> {
    let base = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or("无法定位本地应用数据目录")?);
    if !base.is_absolute() {
        return Err("本地应用数据目录无效".into());
    }
    Ok(base.join("win-monitor-off").join("display-timeout.json"))
}

fn save(file: &Path, data: &Snapshot) -> Result<()> {
    let tmp = file.with_extension("json.tmp");
    let bytes = serde_json::to_vec(data).map_err(|e| e.to_string())?;
    let commit = || -> std::io::Result<()> {
        fs::create_dir_all(file.parent().unwrap())?;
        let mut out = fs::File::create(&tmp)?;
        out.write_all(&bytes)?;
        out.sync_all()?;
        drop(out);
        fs::rename(tmp, file)
    };
    commit().map_err(|e| format!("无法保存恢复记录：{e}"))
}

fn decode(text: &str) -> Result<Snapshot> {
    // Windows PowerShell 5.1 生成的 UTF-8 文件可能带有 BOM。
    serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| {
        format!("恢复记录无效，已保留文件。旧版无 Scheme 的记录请用原版 -Restore 处理。\n{e}")
    })
}

fn should_restore(current: u32, original: u32) -> bool {
    current == TEMPORARY && original != TEMPORARY
}

fn restore_locked(file: &Path) -> Result<()> {
    let text = match fs::read_to_string(file) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("无法读取恢复记录：{e}")),
    };
    let saved = decode(&text)?;
    let id = parse_id(&saved.scheme)?;
    let mut errors = Vec::new();
    // 某一项失败仍应尝试另一项。再次运行时只恢复仍为临时值的项。
    for (source, original) in [(Source::Ac, saved.ac), (Source::Dc, saved.dc)] {
        let result = power::read(id, source).and_then(|now| {
            if should_restore(now, original) {
                power::write(id, source, original)
            } else {
                Ok(())
            }
        });
        if let Err(e) = result {
            errors.push(format!("{source:?}：{e}"));
        }
    }
    // 上次写入可能成功但应用失败，即使本次没有写入也要重试应用。
    if let Err(e) = power::apply(id) {
        errors.push(e);
    }
    if !errors.is_empty() {
        return Err(format!(
            "恢复未完成，已保留记录。请运行 monitor_off.exe -Restore 重试。\n{}",
            errors.join("\n")
        ));
    }
    fs::remove_file(file).map_err(|e| format!("清理恢复记录失败：{e}"))
}

pub fn restore() -> Result<()> {
    let _lock = Lock::acquire(TRANSACTION, 3000)?;
    restore_locked(&path()?)
}

pub fn watchdog() -> Result<()> {
    let _lock = Lock::acquire(TRANSACTION, u32::MAX)?;
    restore_locked(&path()?)
}

pub struct Temporary {
    _lock: Lock,
    file: PathBuf,
    pending: bool,
}
impl Temporary {
    pub fn begin() -> Result<Self> {
        let lock = Lock::acquire(TRANSACTION, 3000)?;
        let file = path()?;
        restore_locked(&file)?;
        let id = power::active()?;
        let saved = Snapshot {
            scheme: format_id(id),
            ac: power::read(id, Source::Ac)?,
            dc: power::read(id, Source::Dc)?,
        };
        let exe = env::current_exe().map_err(|e| e.to_string())?;
        save(&file, &saved)?;
        let mut transaction = Self {
            _lock: lock,
            file,
            pending: true,
        };
        let set = || -> Result<()> {
            // 与主进程使用同一 EXE。看护启动失败时不缩短任何超时。
            Command::new(exe)
                .arg("--watchdog")
                .spawn()
                .map_err(|e| format!("启动恢复进程失败：{e}"))?;
            for (source, original) in [(Source::Ac, saved.ac), (Source::Dc, saved.dc)] {
                if power::active()? != id || power::read(id, source)? != original {
                    return Err("电源设置已更改，本次熄屏已取消".into());
                }
                if original != TEMPORARY {
                    power::write(id, source, TEMPORARY)?;
                }
            }
            if !power::apply(id)? {
                return Err("活动电源方案已更改".into());
            }
            Ok(())
        };
        if let Err(e) = set() {
            transaction.restore()?;
            return Err(e);
        }
        Ok(transaction)
    }
    fn restore(&mut self) -> Result<()> {
        restore_locked(&self.file)?;
        self.pending = false;
        Ok(())
    }
    pub fn finish(mut self) -> Result<()> {
        self.restore()
    }
}
impl Drop for Temporary {
    fn drop(&mut self) {
        if self.pending {
            let _ = self.restore();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_user_changes_and_retry_partial_writes() {
        assert!(should_restore(1, 0));
        assert!(should_restore(1, u32::MAX));
        assert!(!should_restore(1, 1));
        assert!(!should_restore(1200, 600));
        assert!(!should_restore(0, 300));
    }
    #[test]
    fn compatible_and_strict() {
        let old="\u{feff}{\"Scheme\":\"381b4222-f694-41f0-9685-ff5bb260df2e\",\"AC\":0,\"DC\":4294967295}";
        let s = decode(old).unwrap();
        let id = parse_id(&s.scheme).unwrap();
        assert_eq!(format_id(id), s.scheme);
        assert_eq!(
            power::guid_value(windows_sys::core::GUID::from_u128(id)),
            id
        );
        assert!(parse_id("381b4222f69441f09685ff5bb260df2e").is_err());
        for invalid in ["null", "-1", "1.5", "4294967296", "true", "\"1\""] {
            assert!(decode(&old.replace("4294967295", invalid)).is_err());
        }
        assert!(decode(r#"{"AC":0,"DC":1}"#).is_err());
    }
}

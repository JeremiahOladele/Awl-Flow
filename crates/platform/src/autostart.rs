//! "Start Awl when you sign in" (AWL_070.md): one value under the user's
//! Run key. Tests use `Memory`; only the app uses `Registry`.
use std::path::Path;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::core::HSTRING;

pub const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

/// Where the auto-start value lives.
pub trait Store {
    fn get(&self, name: &str) -> Result<Option<String>, String>;
    fn set(&mut self, name: &str, command: &str) -> Result<(), String>;
    fn remove(&mut self, name: &str) -> Result<(), String>;
}

/// An in-memory store for tests; `fail` makes every change fail.
#[derive(Default, Debug)]
pub struct Memory {
    pub values: std::collections::BTreeMap<String, String>,
    pub fail: bool,
}
impl Store for Memory {
    fn get(&self, name: &str) -> Result<Option<String>, String> {
        Ok(self.values.get(name).cloned())
    }
    fn set(&mut self, name: &str, command: &str) -> Result<(), String> {
        if self.fail {
            return Err("fake failure".into());
        }
        self.values.insert(name.into(), command.into());
        Ok(())
    }
    fn remove(&mut self, name: &str) -> Result<(), String> {
        if self.fail {
            return Err("fake failure".into());
        }
        self.values.remove(name);
        Ok(())
    }
}

/// HKCU\Software\Microsoft\Windows\CurrentVersion\Run.
pub struct Registry;
impl Store for Registry {
    fn get(&self, name: &str) -> Result<Option<String>, String> {
        let key = HSTRING::from(RUN_KEY);
        let value = HSTRING::from(name);
        let mut size = 0u32;
        let e = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &key,
                &value,
                RRF_RT_REG_SZ,
                None,
                None,
                Some(&mut size),
            )
        };
        if e.0 == 2 {
            return Ok(None); // ERROR_FILE_NOT_FOUND
        }
        if e.is_err() {
            return Err(format!("{e:?}"));
        }
        let mut buffer = vec![0u16; (size as usize).div_ceil(2) + 1];
        let mut bytes = (buffer.len() * 2) as u32;
        let e = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                &key,
                &value,
                RRF_RT_REG_SZ,
                None,
                Some(buffer.as_mut_ptr().cast()),
                Some(&mut bytes),
            )
        };
        if e.0 == 2 {
            return Ok(None);
        }
        if e.is_err() {
            return Err(format!("{e:?}"));
        }
        let len = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
        Ok(Some(String::from_utf16_lossy(&buffer[..len])))
    }
    fn set(&mut self, name: &str, command: &str) -> Result<(), String> {
        let data: Vec<u16> = command.encode_utf16().chain([0]).collect();
        let e = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(RUN_KEY),
                &HSTRING::from(name),
                REG_SZ.0,
                Some(data.as_ptr().cast()),
                (data.len() * 2) as u32,
            )
        };
        if e.is_err() {
            Err(format!("{e:?}"))
        } else {
            Ok(())
        }
    }
    fn remove(&mut self, name: &str) -> Result<(), String> {
        let e = unsafe {
            RegDeleteKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(RUN_KEY),
                &HSTRING::from(name),
            )
        };
        if e.0 == 2 || e.is_ok() {
            Ok(())
        } else {
            Err(format!("{e:?}"))
        }
    }
}

/// The value's name: the running exe's name without ".exe" (Awl-Flow).
pub fn value_name(exe: &Path) -> String {
    exe.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Awl".into())
}

/// The command Windows runs at sign-in: the exe, and this run's `--config`
/// and `--log` made absolute against `cwd` (sign-in starts elsewhere), and
/// `--autostart`, which allows the sign-in update prompt (AWL_100.md).
pub fn command(exe: &Path, args: &[String], cwd: &Path) -> String {
    let quote = |p: &Path| format!("\"{}\"", p.display());
    let mut out = quote(exe);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--config" || a == "--log" {
            if let Some(v) = it.next() {
                let p = Path::new(v);
                let p = if p.is_absolute() {
                    p.to_path_buf()
                } else {
                    cwd.join(p)
                };
                out.push_str(&format!(" {a} {}", quote(&p)));
            }
        }
    }
    out.push_str(" --autostart");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    /// H7: the command quotes the exe and makes the paths absolute.
    #[test]
    fn h7_command_and_name() {
        let exe = Path::new(r"C:\Users\x\AppData\Local\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe");
        let args: Vec<String> = [
            "--config",
            "config/awl.toml",
            "--log",
            r"D:\logs\a.log",
            "--quit",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let c = command(exe, &args, Path::new(r"C:\Users\x\Desktop\Awl-Rust"));
        assert_eq!(
            c,
            r#""C:\Users\x\AppData\Local\Awl-Rust-Dev\identity\app\Awl-Rust-Dev.exe" --config "C:\Users\x\Desktop\Awl-Rust\config/awl.toml" --log "D:\logs\a.log" --autostart"#
        );
        assert_eq!(value_name(exe), "Awl-Rust-Dev");
        // AWL_100.md U3: no --config or --log, still marked as a sign-in start.
        assert_eq!(
            command(Path::new(r"C:\Awl-Flow.exe"), &[], Path::new(r"C:\")),
            r#""C:\Awl-Flow.exe" --autostart"#
        );
        // AWL_FLOW_RENAME.md N1.
        assert_eq!(value_name(Path::new("D:/apps/Awl-Flow.exe")), "Awl-Flow");
        let mut m = Memory::default();
        m.set("A", "b").unwrap();
        assert_eq!(m.get("A").unwrap().as_deref(), Some("b"));
        m.remove("A").unwrap();
        assert_eq!(m.get("A").unwrap(), None);
    }
}

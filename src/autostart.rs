//! Starting with Windows: the user's own "Run" entry, set only from the menu.

use crate::items::wide;
use std::path::{Path, PathBuf};
use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::*;

const NAME: PCWSTR = w!("RustyGroups");

fn key() -> PCWSTR {
    if cfg!(test) {
        w!("Software\\RustyGroups.UnitTest.Run")
    } else if std::env::var_os("RUSTYGROUPS_CONFIG_DIR").is_some() {
        w!("Software\\RustyGroups.Test.Run")
    } else {
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
    }
}

/// The program the entry starts.
fn entry() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let mut len = std::mem::size_of_val(&buf) as u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key(), NAME, RRF_RT_REG_SZ, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut len)) };
    let n = buf.iter().position(|c| *c == 0)?;
    r.is_ok().then(|| PathBuf::from(String::from_utf16_lossy(&buf[..n]).trim_matches('"')))
}

pub fn is_on() -> bool {
    entry().is_some()
}

pub fn set(on: bool) -> Result<(), String> {
    if on {
        let me = std::env::current_exe().map_err(|e| e.to_string())?;
        write(&steady(&me).unwrap_or(me))
    } else if is_on() {
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, key(), NAME) }.ok().map_err(|e| e.to_string())
    } else {
        Ok(())
    }
}

fn write(exe: &Path) -> Result<(), String> {
    let v = wide(format!("\"{}\"", exe.display()));
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, key(), NAME, REG_SZ.0, Some(v.as_ptr() as *const _), (v.len() * 2) as u32) }.ok().map_err(|e| e.to_string())
}

/// The path of `me` that stays the same after an update: rustyfiles keeps every version in a folder of its own and beside them a link,
/// `current`, to the installed one. None when `me` is not that one, or without the link (a copy of one's own, a portable rustyfiles).
pub fn steady(me: &Path) -> Option<PathBuf> {
    let p = home(me)?.join("current").join(me.file_name()?);
    same(&p, me).then_some(p)
}

/// The folder with all versions of the add-on.
fn home(exe: &Path) -> Option<&Path> {
    exe.parent()?.parent()
}

fn same(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

/// Whether `me` is the installed version and `other` a different one of the same add-on.
fn replaces(me: &Path, other: &Path) -> bool {
    steady(me).is_some() && !same(me, other) && home(me).zip(home(other)).is_some_and(|(a, b)| same(a, b))
}

/// Whether this program is the installed version and the running `other` one that an update has left behind.
pub fn is_update_of(other: &Path) -> bool {
    std::env::current_exe().is_ok_and(|me| replaces(&me, other))
}

/// Whether the entry `e` should lead to `me` instead: an update takes the old version away, or leaves it there when it runs.
fn better(e: &Path, me: &Path) -> bool {
    !e.is_file() || replaces(me, e) || steady(me).is_some_and(|p| same(e, me) && e != p)
}

pub fn follow() {
    if entry().is_some_and(|e| std::env::current_exe().is_ok_and(|me| better(&e, &me))) {
        if let Err(e) = set(true) {
            crate::log(&format!("start with Windows: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_installed_version_takes_the_place_of_an_older_one() {
        let d = std::env::temp_dir().join(format!("rustygroups-versions-{}", std::process::id()));
        let exe = |v: &str| d.join("rustygroups").join(v).join("rustygroups.exe");
        for v in ["0.1.0", "0.2.0"] {
            std::fs::create_dir_all(exe(v).parent().unwrap()).unwrap();
            std::fs::write(exe(v), v).unwrap();
        }
        let (old, new, current) = (exe("0.1.0"), exe("0.2.0"), exe("current"));
        // no link: only an entry that leads nowhere is changed
        assert_eq!(steady(&new), None);
        assert!(!better(&old, &new) && better(&exe("0.0.9"), &new));
        let link = current.parent().unwrap();
        let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(link).arg(new.parent().unwrap()).output().unwrap();
        assert!(made.status.success());
        assert_eq!(steady(&new), Some(current.clone()));
        assert!(better(&old, &new) && better(&new, &new) && !better(&current, &new) && !better(&current, &current));
        assert!(replaces(&new, &old) && replaces(&current, &old) && !replaces(&current, &new));
        // the old one leaves everything as it is, and so does a copy from elsewhere
        assert!(!better(&new, &old) && !better(&current, &old) && !replaces(&old, &new));
        let copy = d.join("copy").join("rustygroups.exe");
        std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
        std::fs::write(&copy, "copy").unwrap();
        assert!(!better(&new, &copy) && !better(&copy, &new) && !replaces(&copy, &old) && !replaces(&new, &copy));
        std::fs::remove_dir(link).unwrap();
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn the_entry_is_made_followed_and_taken_away() {
        let me = std::env::current_exe().unwrap();
        let _ = set(false);
        follow();
        assert!(!is_on(), "never on by itself");
        set(true).unwrap();
        assert_eq!(entry(), Some(me.clone()));
        write(Path::new(r"C:\no such folder\0.1.0\rustygroups.exe")).unwrap();
        follow();
        assert_eq!(entry(), Some(me));
        // another copy that is still there keeps its entry
        let other = PathBuf::from(std::env::var("SystemRoot").unwrap()).join("explorer.exe");
        write(&other).unwrap();
        follow();
        assert_eq!(entry(), Some(other));
        set(false).unwrap();
        assert!(!is_on());
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, key());
        }
    }
}
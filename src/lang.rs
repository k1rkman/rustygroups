//! The language of the texts: English, Romanian or Korean.
//!
//! What the user picked in the menu comes first, then the language rustyfiles is in now (its `look.json`). An older rustyfiles has no
//! such file: then the `--lang` it starts us with, its own setting (started with Windows there is no `--lang`), the language of Windows.

use std::sync::atomic::{AtomicU8, Ordering};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Lang {
    En = 0,
    Ro = 1,
    Ko = 2,
}

/// The place in `CODES` of what the user picked; 0: nothing picked.
static CHOICE: AtomicU8 = AtomicU8::new(0);
static ACTIVE: AtomicU8 = AtomicU8::new(Lang::En as u8);
const CODES: [&str; 4] = ["", "en", "ro", "ko"];

pub fn current() -> Lang {
    match ACTIVE.load(Ordering::Relaxed) {
        1 => Lang::Ro,
        2 => Lang::Ko,
        _ => Lang::En,
    }
}

pub fn t<'a>(english: &'a str, romanian_text: &'a str, korean_text: &'a str) -> &'a str {
    match current() {
        Lang::Ro => romanian_text,
        Lang::Ko => korean_text,
        Lang::En => english,
    }
}

pub fn choice() -> Option<&'static str> {
    Some(CODES[CHOICE.load(Ordering::Relaxed) as usize]).filter(|c| !c.is_empty())
}

pub fn choose(code: Option<&str>) {
    let i = CODES.iter().position(|c| Some(*c) == code).unwrap_or(0);
    CHOICE.store(i as u8, Ordering::Relaxed);
}

/// Works out the language to use from now on.
pub fn apply() {
    let (look, said, theirs) = (crate::look::now(), said("--lang"), setting("language"));
    let windows = from_windows(unsafe { GetUserDefaultUILanguage() });
    ACTIVE.store(pick([choice(), look.language.as_deref(), said.as_deref(), theirs.as_deref()], windows) as u8, Ordering::Relaxed);
}

fn from_windows(id: u16) -> Lang {
    match id & 0x3ff {
        0x18 => Lang::Ro,
        0x12 => Lang::Ko,
        _ => Lang::En,
    }
}

/// What follows `name` in the command line.
pub fn said(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

/// A setting of rustyfiles itself.
pub fn setting(name: &str) -> Option<String> {
    let file = std::path::PathBuf::from(std::env::var_os("APPDATA")?).join(r"rustyfiles\settings.toml");
    value(&std::fs::read_to_string(file).ok()?, name)
}

/// Which language to use: the first that names a language decides, else Windows.
fn pick(said: [Option<&str>; 4], windows: Lang) -> Lang {
    said.into_iter()
        .flatten()
        .find(|c| !c.is_empty() && *c != "system")
        .map_or(windows, from_code)
}

fn from_code(code: &str) -> Lang {
    let lower = code.trim().to_ascii_lowercase();
    let primary = lower.split(['-', '_']).next().unwrap_or("");
    match primary {
        "ro" => Lang::Ro,
        "ko" => Lang::Ko,
        _ => Lang::En,
    }
}

fn value(toml: &str, name: &str) -> Option<String> {
    toml.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == name).map(|(_, v)| v.trim().trim_matches('"').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_that_names_a_language_decides() {
        assert_eq!(pick([None; 4], Lang::Ro), Lang::Ro);
        assert_eq!(pick([None; 4], Lang::Ko), Lang::Ko);
        assert_eq!(pick([None; 4], Lang::En), Lang::En);
        assert_eq!(pick([Some("ro"), Some("en"), Some("en"), Some("de")], Lang::En), Lang::Ro);
        assert_eq!(pick([Some("ko"), Some("en"), Some("ro"), None], Lang::Ro), Lang::Ko);
        assert_eq!(pick([Some("en"), Some("ro"), Some("ro"), None], Lang::Ro), Lang::En);
        assert_eq!(pick([None, Some("ro"), Some("en"), None], Lang::En), Lang::Ro, "rustyfiles' language was changed after it started us");
        assert_eq!(pick([None, Some("ko-KR"), Some("en"), None], Lang::En), Lang::Ko);
        assert_eq!(pick([None, Some("ko_KR"), Some("en"), None], Lang::En), Lang::Ko);
        assert_eq!(pick([None, Some("KO"), Some("en"), None], Lang::En), Lang::Ko);
        assert_eq!(pick([None, None, Some("system"), Some("ro")], Lang::En), Lang::Ro);
        assert_eq!(pick([None, None, Some("system"), Some("system")], Lang::Ko), Lang::Ko);
        assert_eq!(pick([None, None, None, Some("tr")], Lang::Ro), Lang::En, "a language we do not have is English");
        assert_eq!([0x0412, 0x0418, 0x0409].map(from_windows), [Lang::Ko, Lang::Ro, Lang::En]);
        assert_eq!(value("theme = \"dark\"\nlanguage = \"ro\"\n", "language").as_deref(), Some("ro"));
        assert_eq!(value("language_x = \"ro\"\n", "language"), None);
    }
}

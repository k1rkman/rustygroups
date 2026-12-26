//! The language of the texts: English, Romanian or German.
//!
//! What the user picked in the menu comes first, then the language rustyfiles is in now (its `look.json`). An older rustyfiles has no
//! such file: then the `--lang` it starts us with, its own setting (started with Windows there is no `--lang`), the language of Windows.

use std::sync::atomic::{AtomicU8, Ordering};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

/// The place in `CODES` of what the user picked; 0: nothing picked.
static CHOICE: AtomicU8 = AtomicU8::new(0);
static NOW: AtomicU8 = AtomicU8::new(Lang::English as u8);
const CODES: [&str; 4] = ["", "en", "ro", "de"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    English,
    Romanian,
    German,
}

impl Lang {
    /// A language we do not have is English.
    fn named(code: &str) -> Lang {
        match code.to_lowercase().split(['-', '_']).next() {
            Some("ro") => Lang::Romanian,
            Some("de") => Lang::German,
            _ => Lang::English,
        }
    }

    /// From a language identifier of Windows, whose low ten bits are the language without the country.
    fn of_windows(id: u16) -> Lang {
        match id & 0x3ff {
            0x18 => Lang::Romanian,
            0x07 => Lang::German,
            _ => Lang::English,
        }
    }
}

pub fn now() -> Lang {
    match NOW.load(Ordering::Relaxed) {
        n if n == Lang::Romanian as u8 => Lang::Romanian,
        n if n == Lang::German as u8 => Lang::German,
        _ => Lang::English,
    }
}

pub fn t<'a>(english: &'a str, romanian: &'a str, german: &'a str) -> &'a str {
    match now() {
        Lang::English => english,
        Lang::Romanian => romanian,
        Lang::German => german,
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
    let windows = Lang::of_windows(unsafe { GetUserDefaultUILanguage() });
    NOW.store(pick([choice(), look.language.as_deref(), said.as_deref(), theirs.as_deref()], windows) as u8, Ordering::Relaxed);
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

/// The first that names a language decides, else Windows.
fn pick(said: [Option<&str>; 4], windows: Lang) -> Lang {
    said.into_iter().flatten().find(|c| !c.is_empty() && *c != "system").map_or(windows, Lang::named)
}

fn value(toml: &str, name: &str) -> Option<String> {
    toml.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == name).map(|(_, v)| v.trim().trim_matches('"').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_that_names_a_language_decides() {
        use Lang::*;
        assert_eq!([pick([None; 4], Romanian), pick([None; 4], German), pick([None; 4], English)], [Romanian, German, English]);
        assert_eq!(pick([Some("ro"), Some("en"), Some("en"), Some("de")], English), Romanian);
        assert_eq!(pick([Some("en"), Some("ro"), Some("de"), None], Romanian), English);
        assert_eq!(pick([None, Some("de-DE"), Some("en"), None], English), German, "rustyfiles' language was changed after it started us");
        assert_eq!(pick([None, None, Some("system"), Some("ro")], English), Romanian);
        assert_eq!(pick([None, None, Some("system"), Some("system")], German), German);
        assert_eq!(pick([None, None, None, Some("tr")], German), English, "a language we do not have is English");
        assert_eq!([0x0407, 0x0c07, 0x0418, 0x0409].map(Lang::of_windows), [German, German, Romanian, English]);
        assert_eq!(value("theme = \"dark\"\nlanguage = \"ro\"\n", "language").as_deref(), Some("ro"));
        assert_eq!(value("language_x = \"ro\"\n", "language"), None);
    }
}

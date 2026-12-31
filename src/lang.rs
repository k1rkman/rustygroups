//! A menu selection takes precedence over rustyfiles' look, --lang, its settings and Windows.
//! Load packs once at startup so even a dialog on a worker thread can borrow the active strings.

use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;
use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};

#[derive(Deserialize)]
pub struct Texts {
    pub name: String,
    pub zone: String,
    pub empty: String,
    pub add: String,
    pub rename: String,
    pub opacity: String,
    pub roll: String,
    pub open_folder: String,
    pub show_folder: String,
    pub group: String,
    pub hide: String,
    pub new_zone: String,
    pub delete_zone: String,
    pub autostart: String,
    pub automatic: String,
    pub language: String,
    pub quit: String,
    pub confirm_delete: String,
    pub ask_consent: String,
    pub no_consent: String,
    pub folder_error: String,
    pub no_appdata: String,
    /// The others, read with [`x`]. A user's file from before one was added has it in English.
    #[serde(flatten)]
    more: HashMap<String, String>,
}

impl Texts {
    pub fn delete_question(&self, title: &str, count: usize) -> String {
        // Insert user text last: a title can itself contain "{count}".
        self.confirm_delete.replace("{count}", &count.to_string()).replace("{title}", title)
    }
}

pub struct Language {
    pub code: String,
    pub text: Texts,
}

// ACTIVE is zero-based. CHOICE includes the Automatic menu entry at position zero.
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
static CHOICE: AtomicUsize = AtomicUsize::new(0);

pub fn languages() -> &'static [Language] {
    static ALL: OnceLock<Vec<Language>> = OnceLock::new();
    ALL.get_or_init(|| {
        let dir = crate::config::dir().map(|d| d.join("languages"));
        load(dir.as_deref())
    })
}

fn parse(json: &str) -> Option<Texts> {
    let fields: serde_json::Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).ok()?;
    for v in fields.as_object()?.values() {
        let s = v.as_str()?;
        if s.trim().is_empty() || s.contains('\0') {
            return None;
        }
    }
    let text: Texts = serde_json::from_value(fields).ok()?;
    (text.confirm_delete.contains("{title}") && text.confirm_delete.contains("{count}")).then_some(text)
}

fn load(dir: Option<&Path>) -> Vec<Language> {
    let mut all = [
        ("en", include_str!("../languages/en.json")),
        ("de", include_str!("../languages/de.json")),
        ("ko", include_str!("../languages/ko.json")),
        ("ro", include_str!("../languages/ro.json")),
        ("zh-CN", include_str!("../languages/zh-CN.json")),
    ]
    .into_iter()
    .map(|(code, json)| Language { code: code.into(), text: parse(json).expect("invalid built-in translation") })
    .collect::<Vec<_>>();
    let Some(files) = dir.and_then(|d| d.read_dir().ok()) else { return all };
    let mut paths: Vec<_> = files.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json")) {
            continue;
        }
        let Some(code) = path.file_stem().and_then(|s| s.to_str()) else { continue };
        if code.eq_ignore_ascii_case("system") || !code.split('-').all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric())) {
            continue;
        }
        let Some(text) = std::fs::read_to_string(&path).ok().and_then(|s| parse(&s)) else {
            crate::log(&format!("Invalid language file: {}", path.display()));
            continue;
        };
        if let Some(existing) = all.iter_mut().find(|l| l.code.eq_ignore_ascii_case(code)) {
            existing.text = text;
        } else {
            all.push(Language { code: code.into(), text });
        }
    }
    all
}

pub fn t() -> &'static Texts {
    &languages()[ACTIVE.load(Ordering::Relaxed)].text
}

/// The text of `key`: one that a language file does not have is in English.
pub fn x(key: &'static str) -> &'static str {
    static ENGLISH: OnceLock<Texts> = OnceLock::new();
    let english = || ENGLISH.get_or_init(|| parse(include_str!("../languages/en.json")).expect("invalid built-in translation"));
    t().more.get(key).or_else(|| english().more.get(key)).map_or(key, String::as_str)
}

pub fn choice() -> Option<&'static str> {
    let index = CHOICE.load(Ordering::Relaxed).checked_sub(1)?;
    Some(&languages()[index].code)
}

pub fn choose(code: Option<&str>) {
    let index = code.and_then(|c| find(languages(), c));
    CHOICE.store(index.map_or(0, |i| i + 1), Ordering::Relaxed);
}

/// Prefer an exact tag, then a less specific one. Rustyfiles calls Simplified Chinese zh-Hans.
fn find(all: &[Language], code: &str) -> Option<usize> {
    let tag = code.trim().replace('_', "-");
    let mut part = tag.as_str();
    let exact = |c: &str| all.iter().position(|l| l.code.eq_ignore_ascii_case(c));
    loop {
        if let Some(index) = exact(part) {
            return Some(index);
        }
        if part.eq_ignore_ascii_case("zh") || part.eq_ignore_ascii_case("zh-Hans") {
            return exact("zh-CN");
        }
        part = part.rsplit_once('-')?.0;
    }
}

/// The first explicit language decides. As before, an unsupported language falls back to English.
fn pick(all: &[Language], sources: [Option<&str>; 4], windows: &str) -> usize {
    let code = sources.into_iter().flatten().map(str::trim).find(|s| !s.is_empty() && !s.eq_ignore_ascii_case("system"));
    find(all, code.unwrap_or(windows)).unwrap_or(0)
}

pub fn apply() {
    let (look, said, theirs) = (crate::look::now(), said("--lang"), setting("language"));
    let mut name = [0u16; 85];
    let n = unsafe { LCIDToLocaleName(GetUserDefaultUILanguage() as u32, Some(&mut name), 0) };
    let windows = String::from_utf16_lossy(&name[..(n - 1).max(0) as usize]);
    let sources = [choice(), look.language.as_deref(), said.as_deref(), theirs.as_deref()];
    ACTIVE.store(pick(languages(), sources, &windows), Ordering::Relaxed);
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

fn value(toml: &str, name: &str) -> Option<String> {
    toml.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == name).map(|(_, v)| v.trim().trim_matches('"').to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_that_names_a_language_decides() {
        let all = load(None);
        let selected = |sources, windows| all[pick(&all, sources, windows)].code.as_str();
        assert_eq!(selected([None; 4], "ro-RO"), "ro");
        assert_eq!(selected([None; 4], "en-US"), "en");
        assert_eq!(selected([Some("ro"), Some("en"), Some("en"), Some("de")], "en"), "ro");
        assert_eq!(selected([Some("en"), Some("ro"), Some("ro"), None], "ro"), "en");
        assert_eq!(selected([None, Some("ro"), Some("en"), None], "en"), "ro");
        assert_eq!(selected([None, None, Some("system"), Some("ro")], "en"), "ro");
        assert_eq!(selected([None, None, Some("system"), Some("system")], "ro"), "ro");
        assert_eq!(selected([None, None, None, Some("tr")], "ro"), "en");
        assert_eq!(selected([None, Some("zh-Hans"), Some("en"), None], "ro"), "zh-CN");
        assert_eq!(selected([Some("zh_CN"), Some("ro"), None, None], "en"), "zh-CN");
        assert_eq!(selected([None; 4], "zh-CN"), "zh-CN");
        assert_eq!(selected([None, Some("de-DE"), Some("en"), None], "ro"), "de");
        assert_eq!(selected([None; 4], "de-AT"), "de");
        assert_eq!(selected([None, Some("ko_KR"), Some("en"), None], "ro"), "ko");
        assert_eq!(selected([None; 4], "ko-KR"), "ko");
        assert_eq!(selected([None, None, Some("zh"), None], "en"), "zh-CN");
        assert_eq!(value("theme = \"dark\"\nlanguage = \"ro\"\n", "language").as_deref(), Some("ro"));
        assert_eq!(value("language_x = \"ro\"\n", "language"), None);
    }

    #[test]
    fn no_two_entries_of_a_menu_share_an_access_key() {
        for l in load(None) {
            let t = &l.text;
            let menu = [&t.add, &t.rename, &t.opacity, &t.roll, &t.hide, &t.new_zone, &t.delete_zone, &t.autostart, &t.language];
            let mut keys: Vec<_> = menu.iter().map(|s| s.split_once('&').unwrap().1.chars().next().unwrap().to_lowercase().to_string()).collect();
            keys.sort();
            keys.dedup();
            assert_eq!(keys.len(), menu.len(), "{}", l.code);
        }
    }

    #[test]
    fn every_text_is_in_every_language_and_an_older_pack_stays_valid() {
        let all = load(None);
        let keys = |t: &Texts| t.more.keys().cloned().collect::<std::collections::BTreeSet<_>>();
        let holes = |s: &str| s.matches('{').count();
        for l in &all {
            assert_eq!(keys(&l.text), keys(&all[0].text), "{}", l.code);
            for (k, v) in &l.text.more {
                assert_eq!(holes(v), holes(&all[0].text.more[k]), "{} {k}", l.code);
            }
        }
        let sources = [
            include_str!("main.rs"),
            include_str!("settings.rs"),
            include_str!("themes.rs"),
            include_str!("themes/editor.rs"),
            include_str!("shortcuts.rs"),
            include_str!("desktop_menu.rs"),
        ];
        for key in sources.iter().flat_map(|s| s.split("lang::x(\"").skip(1)).map(|s| s.split('"').next().unwrap()) {
            assert!(all[0].text.more.contains_key(key), "{key}");
        }
        // one of 0.11: only the first texts
        let mut old: serde_json::Map<String, serde_json::Value> = serde_json::from_str(include_str!("../languages/ro.json")).unwrap();
        old.retain(|k, _| !all[0].text.more.contains_key(k));
        old.insert("remove".into(), "Scoate din zonă".into());
        assert!(parse(&serde_json::to_string(&old).unwrap()).is_some());
        assert_eq!((x("lock"), x("no such text")), ("Lock zone", "no such text"));
    }

    #[test]
    fn a_pack_can_override_or_add_a_language() {
        let d = std::env::temp_dir().join(format!("rustygroups-languages-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let zh = include_str!("../languages/zh-CN.json");
        let original = parse(zh).unwrap();
        assert!(original.delete_question("工作 {count}", 3).contains("工作 {count}"));
        assert!(original.delete_question("工作", 3).contains("3 个项目"));
        assert!(parse(&zh.replace("{title}", "")).is_none());
        assert!(parse(&zh.replace("\"分组\"", "\"\"")).is_none());
        std::fs::write(d.join("zh-CN.json"), format!("\u{feff}{}", zh.replace("分组", "区域"))).unwrap();
        std::fs::write(d.join("fr.json"), zh.replace("分组", "Groupe")).unwrap();
        std::fs::write(d.join("ro.json"), "{}").unwrap();
        let all = load(Some(&d));
        assert_eq!(all.len(), 6);
        assert_eq!(all[find(&all, "zh-Hans").unwrap()].text.zone, "区域");
        assert_eq!(all[find(&all, "fr-FR").unwrap()].text.zone, "Groupe");
        assert_eq!(all[find(&all, "ro").unwrap()].text.zone, "Zona");
        std::fs::remove_dir_all(d).unwrap();
    }
}

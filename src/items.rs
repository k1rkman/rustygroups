//! The folder's contents: read, drawn as icons and watched on a thread of its own, so a slow disk never holds the window.

use std::collections::HashMap;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, SIZE, WAIT_TIMEOUT, WPARAM};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Com::*;
use windows::Win32::System::Threading::WaitForMultipleObjects;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Premultiplied BGRA, top row first.
#[derive(Clone, PartialEq)]
pub struct Picture {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

#[derive(Clone, PartialEq)]
pub struct Item {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub icon: Option<Picture>,
    /// Last count from the background watcher, shared by the bin icon and its menu.
    pub bin_full: Option<bool>,
    pub bytes: u64,
    pub created: u64,
    pub modified: u64,
}

impl Item {
    pub fn kind(&self) -> String {
        if self.is_dir {
            return "Folder".into();
        }
        self.path.extension().map(|x| x.to_string_lossy().to_uppercase()).unwrap_or_else(|| "File".into())
    }
    pub fn size_text(&self) -> String {
        if self.is_dir {
            return String::new();
        }
        let mut size = self.bytes as f64;
        for unit in ["B", "KB", "MB", "GB", "TB"] {
            if size < 1024. || unit == "TB" {
                return if unit == "B" { format!("{} B", self.bytes) } else { format!("{size:.1} {unit}") };
            }
            size /= 1024.;
        }
        String::new()
    }
    pub fn date_text(&self) -> String {
        use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
        use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
        if self.modified == 0 {
            return String::new();
        }
        let ft = FILETIME { dwLowDateTime: self.modified as u32, dwHighDateTime: (self.modified >> 32) as u32 };
        let (mut utc, mut d) = (SYSTEMTIME::default(), SYSTEMTIME::default());
        unsafe {
            if FileTimeToSystemTime(&ft, &mut utc).is_err() || SystemTimeToTzSpecificLocalTime(None, &utc, &mut d).is_err() {
                return String::new();
            }
        }
        format!("{:04}-{:02}-{:02} {:02}:{:02}", d.wYear, d.wMonth, d.wDay, d.wHour, d.wMinute)
    }
}

pub type Shared = Arc<Mutex<Result<Vec<Item>, String>>>;

pub fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain([0]).collect()
}

/// What a zone shows.
#[derive(Clone)]
pub enum Source {
    Folder(PathBuf, Vec<PathBuf>),
    /// These files, in this order; the folders are the ones to watch for changes to them.
    Files {
        files: Vec<PathBuf>,
        watch: Vec<PathBuf>,
    },
}

/// Watches `source` until the returned flag is set, posting `msg` to `hwnd` whenever it has read `out` anew; its `WPARAM` is 1 when nothing in it changed.
pub fn watch(source: Source, icon: i32, hwnd: HWND, msg: u32, out: Shared) -> Arc<AtomicBool> {
    let stop = Arc::new(AtomicBool::new(false));
    let (flag, hwnd) = (stop.clone(), hwnd.0 as isize);
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let (mut dirs, has_bin) = match &source {
            Source::Folder(f, icons) => (vec![f.clone()], icons.iter().any(|p| crate::desktop::is_bin(p))),
            Source::Files { files, watch } => (watch.clone(), files.iter().any(|f| crate::desktop::is_bin(f))),
        };
        dirs.truncate(64);
        // Windows sometimes has no icon at the first asking (several zones asking at once): asked again, but not for ever
        let mut again = 5;
        let mut thumbs = Thumbs::default();
        let mut first = true;
        // how many times in a row there was nothing new
        let mut idle = 0;
        while !flag.load(Ordering::Relaxed) {
            // the watch starts before the read, so a change during the read is not lost
            let filter = FILE_NOTIFY_CHANGE_FILE_NAME
                | FILE_NOTIFY_CHANGE_DIR_NAME
                | FILE_NOTIFY_CHANGE_ATTRIBUTES
                | FILE_NOTIFY_CHANGE_LAST_WRITE
                | FILE_NOTIFY_CHANGE_SIZE;
            let changes: Vec<HANDLE> =
                dirs.iter().filter_map(|d| FindFirstChangeNotificationW(PCWSTR(wide(d).as_ptr()), false, filter).ok()).collect();
            let close = |all: &[HANDLE]| {
                for c in all {
                    let _ = FindCloseChangeNotification(*c);
                }
            };
            let mut list = match &source {
                Source::Folder(f, icons) => read(f, icon).map(|mut items| {
                    items.extend(icons.iter().filter_map(|p| look(p, true, icon)));
                    items
                }),
                Source::Files { files, .. } => {
                    Ok(files.iter().filter_map(|p| look(p, crate::desktop::is_system(p) || p.metadata().ok()?.is_dir(), icon)).collect())
                }
            };
            if flag.load(Ordering::Relaxed) {
                close(&changes);
                break;
            }
            let mut state = has_bin.then(bin_full).flatten();
            if let (Some(full), Ok(items)) = (state, &mut list) {
                set_bin_icon(items, full, icon);
            }
            let missing = again > 0 && list.as_ref().is_ok_and(|v| v.iter().any(|i| i.icon.is_none()));
            let mut give = |list: &Result<Vec<Item>, String>| {
                let mut o = out.lock().unwrap();
                let same = !std::mem::take(&mut first) && *o == *list;
                // sizes and dates change with every write to a log
                let calm = same || matches!((&*o, list), (Ok(a), Ok(b)) if a.iter().map(|i| (&i.path, &i.name, &i.icon)).eq(b.iter().map(|i| (&i.path, &i.name, &i.icon))));
                if !same {
                    o.clone_from(list);
                }
                drop(o);
                let _ = PostMessageW(HWND(hwnd as *mut _), msg, WPARAM(same as usize), LPARAM(0));
                calm
            };
            // the icons at once, the thumbnails as they are ready: making them for many photos takes a while
            let todo = list.as_mut().map(|v| thumbs.known(v, crate::desktop::icons_only())).unwrap_or_default();
            idle = if give(&list) { idle + 1 } else { 0 };
            let more = !todo.is_empty();
            let mut shown = std::time::Instant::now();
            for (i, stamp) in todo {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(v) = &mut list else { break };
                if let Some(p) = thumbs.make(&v[i].path, stamp, icon) {
                    v[i].icon = Some(p);
                    if shown.elapsed().as_millis() > 300 {
                        give(&list);
                        shown = std::time::Instant::now();
                    }
                }
            }
            if flag.load(Ordering::Relaxed) {
                close(&changes);
                break;
            }
            if more {
                give(&list);
            }
            if changes.is_empty() {
                // the folder is away (an unplugged drive): look again now and then
                std::thread::sleep(std::time::Duration::from_secs(2));
            } else {
                let start = std::time::Instant::now();
                let mut last = std::time::Instant::now();
                while !flag.load(Ordering::Relaxed) && WaitForMultipleObjects(&changes, false, 500) == WAIT_TIMEOUT {
                    // Query the shell on this worker only. No subscriptions to other users' folders,
                    // and no rescanning a whole folder of shortcuts on each bin change.
                    if has_bin && last.elapsed() >= std::time::Duration::from_secs(3) {
                        last = std::time::Instant::now();
                        if let Some(full) = bin_full() {
                            if state != Some(full) {
                                if let Ok(items) = &mut *out.lock().unwrap() {
                                    if set_bin_icon(items, full, icon) {
                                        state = Some(full);
                                        let _ = PostMessageW(HWND(hwnd as *mut _), msg, WPARAM(0), LPARAM(0));
                                    }
                                }
                            }
                        }
                    }
                    if missing {
                        again -= 1;
                        break;
                    }
                }
                close(&changes);
                if start.elapsed().as_secs() > 2 {
                    idle = 0;
                }
                // many files arriving at once are read once; a file written to all the time (a log) is looked at less and less
                std::thread::sleep(std::time::Duration::from_millis(150 << idle.min(4)));
            }
        }
        CoUninitialize();
    });
    stop
}

fn read(folder: &Path, icon: i32) -> Result<Vec<Item>, String> {
    let mut v: Vec<Item> = std::fs::read_dir(folder)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            if m.file_attributes() & (FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0) != 0 {
                return None;
            }
            look(&e.path(), m.is_dir(), icon)
        })
        .collect();
    v.sort_by_cached_key(|i| (!i.is_dir, i.name.to_lowercase()));
    Ok(v)
}

fn look(path: &Path, is_dir: bool, icon: i32) -> Option<Item> {
    let (name, icon) = unsafe { shell_look(path, icon) };
    let name = name.or_else(|| path.file_name().map(|n| n.to_string_lossy().into_owned()))?;
    let (bytes, created, modified) = path.metadata().map(|m| (m.file_size(), m.creation_time(), m.last_write_time())).unwrap_or_default();
    Some(Item { path: path.to_path_buf(), is_dir, name, icon, bin_full: None, bytes, created, modified })
}

/// The name as Windows shows it.
pub fn name(path: &Path) -> String {
    unsafe { shell_name(path) }.unwrap_or_else(|| path.file_name().unwrap_or_default().to_string_lossy().into_owned())
}

unsafe fn shell_name(path: &Path) -> Option<String> {
    let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide(path).as_ptr()), None).ok()?;
    let p = item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?;
    let s = p.to_string().ok();
    CoTaskMemFree(Some(p.0 as *const _));
    s
}

/// When the file was last written, and its size: another picture may be in it when they differ.
type Stamp = (u64, u64);

/// The thumbnails made so far, so that a change to one file does not make them all again. None: Windows has none for that file.
#[derive(Default)]
struct Thumbs(HashMap<PathBuf, (Stamp, Option<Picture>)>);

impl Thumbs {
    /// Puts in the ones there are and returns the files still to be asked for; none with Explorer's "never thumbnails" (`icons_only`).
    fn known(&mut self, items: &mut [Item], icons_only: bool) -> Vec<(usize, Stamp)> {
        if icons_only {
            self.0.clear();
            return Vec::new();
        }
        let here: std::collections::HashSet<_> = items.iter().map(|i| i.path.clone()).collect();
        self.0.retain(|p, _| here.contains(p));
        let mut todo = Vec::new();
        for (n, item) in items.iter_mut().enumerate() {
            let Some(stamp) = has_thumbnail(&item.path) else { continue };
            match self.0.get(&item.path) {
                Some((s, pic)) if *s == stamp => {
                    if pic.is_some() {
                        item.icon.clone_from(pic);
                    }
                }
                _ => todo.push((n, stamp)),
            }
        }
        todo
    }

    unsafe fn make(&mut self, path: &Path, stamp: Stamp, size: i32) -> Option<Picture> {
        let pic = shell_picture(path, size, SIIGBF_THUMBNAILONLY);
        // a file still being copied here cannot be read yet: asked again when it is complete
        if pic.is_some() || std::fs::File::open(path).is_ok() {
            self.0.insert(path.to_path_buf(), (stamp, pic.clone()));
        }
        pic
    }
}

/// Whether to ask for a thumbnail. Not for a file that is only in the cloud, which that would download, and not for shortcuts and
/// folders: the desktop shows their icon.
fn has_thumbnail(path: &Path) -> Option<Stamp> {
    if path.extension().is_some_and(|e| ["lnk", "url", "exe"].iter().any(|x| e.eq_ignore_ascii_case(x))) {
        return None;
    }
    let m = path.symlink_metadata().ok()?;
    let away = FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;
    (m.is_file() && m.file_attributes() & away.0 == 0).then(|| (m.last_write_time(), m.file_size()))
}

/// The name and the icon; the thumbnail, where there is one, comes later.
unsafe fn shell_look(path: &Path, size: i32) -> (Option<String>, Option<Picture>) {
    (shell_name(path), shell_picture(path, size, SIIGBF_ICONONLY))
}

unsafe fn shell_picture(path: &Path, size: i32, kind: SIIGBF) -> Option<Picture> {
    let f: IShellItemImageFactory = SHCreateItemFromParsingName(PCWSTR(wide(path).as_ptr()), None).ok()?;
    let b = f.GetImage(SIZE { cx: size, cy: size }, kind).ok()?;
    let p = pixels(b);
    let _ = DeleteObject(b);
    p
}

unsafe fn pixels(b: HBITMAP) -> Option<Picture> {
    let mut bm = BITMAP::default();
    if GetObjectW(b, std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _)) == 0 {
        return None;
    }
    let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
    let mut bi = BITMAPINFO::default();
    bi.bmiHeader = BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..Default::default() };
    let mut px = vec![0u32; (w * h) as usize];
    let dc = GetDC(None);
    let n = GetDIBits(dc, b, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
    ReleaseDC(None, dc);
    if n == 0 {
        return None;
    }
    // nothing drawn at all is no icon
    if px.iter().all(|p| *p == 0) {
        return None;
    }
    // an icon without an alpha channel comes with alpha 0 everywhere: it is opaque
    if px.iter().all(|p| p >> 24 == 0) {
        px.iter_mut().for_each(|p| *p |= 0xff00_0000);
    }
    Some(Picture { w, h, px })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_shows_itself_and_a_cloud_file_is_left_alone() {
        let d = std::env::temp_dir().join(format!("rustygroups-thumbs-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        // 40 x 20, all red
        let bmp = |blue: u8| {
            let mut b = b"BM".to_vec();
            for n in [54 + 2400u32, 0, 54, 40, 40, 20, 1 | 24 << 16, 0, 2400, 0, 0, 0, 0] {
                b.extend(n.to_le_bytes());
            }
            (0..800).for_each(|_| b.extend([blue, 0, 255 - blue]));
            b
        };
        let (photo, text) = (d.join("photo.bmp"), d.join("odd.rustygroups-test"));
        std::fs::write(&photo, bmp(0)).unwrap();
        std::fs::write(&text, "x").unwrap();
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let mut thumbs = Thumbs::default();
            let mut items = read(&d, 48).unwrap();
            let todo = thumbs.known(&mut items, false);
            assert_eq!(todo.len(), 2);
            for (i, stamp) in todo {
                let pic = thumbs.make(&items[i].path, stamp, 48);
                assert_eq!(pic.is_some(), items[i].path == photo, "{}", items[i].path.display());
                if let Some(p) = pic {
                    assert!(p.w > p.h, "the picture's own shape: {} x {}", p.w, p.h);
                    let mid = p.px[(p.h / 2 * p.w + p.w / 2) as usize];
                    assert!(mid >> 24 == 255 && mid >> 16 & 255 > 200 && mid & 255 < 60, "{mid:x}");
                }
            }
            // both are known now; a file with another content is asked for again
            assert!(thumbs.known(&mut items, false).is_empty());
            assert!(items.iter().any(|i| i.path == photo && i.icon.as_ref().is_some_and(|p| p.w > p.h)));
            std::fs::write(&photo, [bmp(255), vec![0]].concat()).unwrap();
            assert_eq!(thumbs.known(&mut items, false).len(), 1);
            // "Always show icons, never thumbnails"
            assert!(thumbs.known(&mut items, true).is_empty() && thumbs.0.is_empty());
            let _ = SetFileAttributesW(PCWSTR(wide(&photo).as_ptr()), FILE_ATTRIBUTE_OFFLINE);
            assert_eq!(has_thumbnail(&photo), None);
            CoUninitialize();
        }
        assert_eq!(has_thumbnail(Path::new(r"C:\Windows")), None);
        assert_eq!(has_thumbnail(Path::new(r"C:\Windows\explorer.exe")), None);
        std::fs::remove_dir_all(d).unwrap();
    }
}

#[cfg(test)]
pub static TEST_BIN: std::sync::atomic::AtomicI8 = std::sync::atomic::AtomicI8::new(-1);
fn bin_full() -> Option<bool> {
    #[cfg(test)]
    match TEST_BIN.load(Ordering::Relaxed) {
        0 => return Some(false),
        1 => return Some(true),
        _ => {}
    }
    query_bin()
}
fn query_bin() -> Option<bool> {
    let mut info = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    unsafe {
        SHQueryRecycleBinW(PCWSTR::null(), &mut info).ok()?;
    }
    Some(info.i64NumItems > 0)
}

fn set_bin_icon(items: &mut [Item], full: bool, size: i32) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{CopyImage, DestroyIcon, GetIconInfo, HICON, ICONINFO, IMAGE_ICON, LR_DEFAULTCOLOR};
    let Some(item) = items.iter_mut().find(|i| crate::desktop::is_bin(&i.path)) else { return false };
    item.bin_full = Some(full);
    let mut stock = SHSTOCKICONINFO { cbSize: std::mem::size_of::<SHSTOCKICONINFO>() as u32, ..Default::default() };
    let mut icon = ICONINFO::default();
    unsafe {
        if SHGetStockIconInfo(
            if full { SIID_RECYCLERFULL } else { SIID_RECYCLER },
            SHGSI_ICON | SHGSI_LARGEICON | SHGSI_SYSICONINDEX,
            &mut stock,
        )
        .is_err()
        {
            return false;
        }
        // Prefer the shell's 48px artwork over the 32px stock fallback.
        use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
        let big = SHGetImageList::<IImageList>(SHIL_EXTRALARGE as i32)
            .and_then(|list| list.GetIcon(stock.iSysImageIndex, ILD_TRANSPARENT.0))
            .ok();
        let original = big.unwrap_or(stock.hIcon);
        let scaled = CopyImage(HANDLE(original.0), IMAGE_ICON, size, size, LR_DEFAULTCOLOR).ok().map(|h| HICON(h.0));
        let result = GetIconInfo(scaled.unwrap_or(original), &mut icon);
        if let Some(h) = scaled {
            let _ = DestroyIcon(h);
        }
        if let Some(h) = big {
            let _ = DestroyIcon(h);
        }
        let _ = DestroyIcon(stock.hIcon);
        if result.is_err() {
            return false;
        }
        let pic = pixels(icon.hbmColor);
        let _ = DeleteObject(icon.hbmMask);
        let _ = DeleteObject(icon.hbmColor);
        if let Some(pic) = pic {
            item.icon = Some(pic);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod bin_tests {
    use super::*;
    #[test]
    fn switch_between_real_windows_bin_icons_without_changing_the_bin() {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        }
        let mut items = [look(Path::new(crate::desktop::BIN), true, 48).unwrap()];
        assert!(query_bin().is_some());
        assert!(set_bin_icon(&mut items, false, 48));
        assert_eq!(items[0].bin_full, Some(false));
        let empty = items[0].icon.as_ref().unwrap().px.clone();
        assert!(set_bin_icon(&mut items, true, 48));
        assert_eq!(items[0].bin_full, Some(true));
        assert!(empty != items[0].icon.as_ref().unwrap().px);
        assert!(set_bin_icon(&mut items, false, 48));
        assert_eq!(items[0].bin_full, Some(false));
        assert!(empty == items[0].icon.as_ref().unwrap().px);
        for size in [16, 32, 64, 96] {
            assert!(set_bin_icon(&mut items, true, size));
            let pic = items[0].icon.as_ref().unwrap();
            assert_eq!((pic.w, pic.h), (size, size));
        }
        unsafe {
            CoUninitialize();
        }
    }
}

//! Native per-window controls. Nothing is drawn over the zone name.
use super::*;
use options::{Sort, View};
const DESKTOP_ICONS: [(usize, &str, &str); 5] = [
    (70, desktop::SYSTEM[0], "this_pc"),
    (71, desktop::SYSTEM[1], "user_files"),
    (72, desktop::SYSTEM[2], "network"),
    (36, desktop::BIN, "recycle_bin"),
    (73, desktop::SYSTEM[4], "control_panel"),
];

fn shows_icon(zone: &Zone, path: &str) -> bool {
    if zone.folder.is_some() {
        zone.options.shows_icon(path)
    } else {
        zone.members.iter().any(|m| config::same(&m.path, Path::new(path)))
    }
}

const ICONS: &[i32] = &[16, 20, 24, 32, 40, 48, 56, 64, 80, 96];
const PADDING: &[i32] = &[4, 6, 8, 10, 12, 16];
const PADDING_MENU: usize = 1120;
/// Shared by all zones: the animation, the opening and the closing, each with its four speeds in milliseconds.
const PACE_MENU: usize = 400;
const PACES: [(&str, [u32; 4]); 3] = [
    ("anim_speed", [0, 110, config::Pace::ANIMATION, 400]),
    ("open_delay", [0, 50, config::Pace::OPEN, 400]),
    ("close_delay", [0, 50, config::Pace::CLOSE, 800]),
];
/// None, then the offered ones, then one written in the file.
const SHORTCUT_MENU: usize = 420;
/// All of it, then these percents.
const ROLLED_MENU: usize = 440;
const ROLLED: [u8; 5] = [80, 60, 40, 20, 10];
const GAPS: &[i32] = &[0, 2, 3, 4, 6, 8, 12, 16];
const FONT_SIZES: &[i32] = &[9, 10, 11, 12, 13, 14, 16, 18, 20, 24];
const FONTS: &[&str] = &["Segoe UI", "Segoe UI Variable Text", "Arial", "Calibri", "Consolas", "Tahoma", "Verdana"];
pub(super) fn check(m: HMENU, id: usize, name: &str, on: bool) {
    entry(m, if on { MF_STRING | MF_CHECKED } else { MF_STRING }, id, name)
}
pub(super) fn submenu(m: HMENU, name: &str, fill: impl FnOnce(HMENU)) {
    if let Ok(s) = unsafe { CreatePopupMenu() } {
        fill(s);
        entry(m, MF_POPUP, s.0 as usize, name);
    }
}
fn numbers(m: HMENU, name: &str, base: usize, values: &[i32], value: Option<i32>) {
    submenu(m, name, |s| {
        check(s, base, lang::x("default"), value.is_none());
        for (i, n) in values.iter().enumerate() {
            check(s, base + i + 1, &format!("{n} px"), value == Some(*n))
        }
    });
}
pub fn append(m: HMENU, z: &Zone, library: &themes::Library) {
    let o = &z.options;
    check(m, 20, lang::x("lock"), o.locked);
    submenu(m, lang::x("settings"), |s| {
        submenu(s, lang::x("snap"), |p| {
            check(p, 60, lang::x("taskbar"), !o.no_snap_taskbar);
            check(p, 61, lang::x("screen_edges"), !o.no_snap_screen);
            check(p, 62, lang::x("other_zones"), !o.no_snap_groups);
        });
        submenu(s, lang::x("title_bar"), |p| {
            check(p, 21, lang::x("top"), !o.bottom);
            check(p, 22, lang::x("bottom"), o.bottom);
            check(p, 23, lang::x("center_title"), o.centered);
            numbers(p, lang::x("title_size"), 1100, FONT_SIZES, o.title_size);
        });
        submenu(s, lang::x("collapse"), |p| {
            check(p, 64, lang::x("auto"), o.collapse_down.is_none());
            check(p, 65, lang::x("up"), o.collapse_down == Some(false));
            check(p, 66, lang::x("down"), o.collapse_down == Some(true));
        });
        entry(s, MF_SEPARATOR, 0, "");
        submenu(s, lang::x("view"), |p| {
            check(p, 24, lang::x("icons"), o.view == View::Icons);
            check(p, 25, lang::x("list"), o.view == View::List);
            check(p, 26, lang::x("details"), o.view == View::Details);
            entry(p, MF_SEPARATOR, 0, "");
            if o.view != View::Icons {
                let auto = if o.view == View::List { o.list_width.is_none() } else { o.manual_details.is_none() };
                check(p, 63, lang::x("auto_fit"), auto);
                check(p, 67, lang::x("alternating"), o.alternating_rows);
            }
            if o.view == View::Icons {
                check(p, 34, lang::x("manual_layout"), o.grid);
                if o.grid {
                    entry(p, MF_STRING, 35, lang::x("reset_positions"));
                }
            }
            if o.view == View::Details {
                submenu(p, lang::x("column_header"), |p| {
                    for (i, label) in [lang::x("center"), lang::x("left"), lang::x("right")].iter().enumerate() {
                        check(p, 50 + i, label, o.align.unwrap_or(0) == i as i32);
                    }
                    entry(p, MF_SEPARATOR, 0, "");
                    for (i, n) in [20, 24, 28, 32, 40].iter().enumerate() {
                        check(p, 53 + i, &lang::x("px_high").replace("{n}", &n.to_string()), o.column_height.unwrap_or(20) == *n);
                    }
                });
            }
        });
        submenu(s, lang::x("desktop_icons"), |p| {
            for (id, path, key) in DESKTOP_ICONS {
                check(p, id, lang::x(key), shows_icon(z, path));
            }
        });
        if z.folder.is_some() {
            submenu(s, lang::x("sort"), |p| {
                for (i, (mode, name)) in [
                    (Sort::Name, lang::x("by_name")),
                    (Sort::Type, lang::x("by_type")),
                    (Sort::Created, lang::x("by_created")),
                    (Sort::Modified, lang::x("by_modified")),
                    (Sort::Manual, lang::x("by_manual")),
                ]
                .iter()
                .enumerate()
                {
                    check(p, 27 + i, name, *mode == o.sort);
                }
                check(p, 33, lang::x("by_size"), o.sort == Sort::Size);
                if o.sort != Sort::Manual {
                    check(p, 32, lang::x("descending"), o.descending);
                }
            });
        }
        entry(s, MF_SEPARATOR, 0, "");
        submenu(s, lang::x("icons_text"), |s| {
            numbers(s, lang::x("icon_size"), 1000, ICONS, o.icon);
            numbers(s, lang::x("spacing"), 1020, GAPS, o.gap);
            numbers(s, lang::x("padding"), PADDING_MENU, PADDING, config::vertical_padding());
            check(s, 38, lang::x("desktop_labels"), o.desktop_labels);
            submenu(s, lang::x("font"), |p| {
                check(p, 1060, lang::x("follow"), o.font.is_none());
                for (i, f) in FONTS.iter().enumerate() {
                    check(p, 1061 + i, f, o.font.as_deref() == Some(*f));
                }
            });
            numbers(s, lang::x("label_size"), 1080, FONT_SIZES, o.font_size);
        });
        check(s, 37, lang::x("rounded"), !o.square_corners);
        themes::append(s, z, library);
        submenu(s, &t().opacity, |p| {
            for n in (0..=100).step_by(10) {
                check(p, 1200 + n, &format!("{n}%"), z.opacity as usize == n)
            }
        });
        submenu(s, lang::x("rolled_opacity"), |p| {
            check(p, ROLLED_MENU, "100%", o.rolled_opacity.unwrap_or(100) >= 100);
            for (i, n) in ROLLED.iter().enumerate() {
                check(p, ROLLED_MENU + 1 + i, &format!("{n}%"), o.rolled_opacity == Some(*n));
            }
        });
        submenu(s, lang::x("to_front"), |p| {
            let now = config::shortcut();
            check(p, SHORTCUT_MENU, lang::x("none"), now.is_none());
            for (i, keys) in front::OFFERED.iter().enumerate() {
                check(p, SHORTCUT_MENU + 1 + i, keys, now.as_deref() == Some(keys));
            }
            if let Some(own) = now.filter(|n| !front::OFFERED.contains(&n.as_str())) {
                check(p, SHORTCUT_MENU + 1 + front::OFFERED.len(), &own.replace('&', "&&"), true);
            }
        });
        submenu(s, lang::x("pace"), |p| {
            let now = [config::pace().animation(), config::pace().open(), config::pace().close()];
            for (i, (name, speeds)) in PACES.iter().enumerate() {
                submenu(p, lang::x(name), |q| {
                    for (j, label) in [lang::x("none"), lang::x("fast"), lang::x("normal"), lang::x("slow")].iter().enumerate() {
                        check(q, PACE_MENU + i * 4 + j, label, now[i] == speeds[j]);
                    }
                });
            }
        });
    });
    submenu(m, lang::x("layouts"), |s| {
        entry(s, MF_STRING, 40, lang::x("back_up"));
        entry(s, MF_STRING, 41, lang::x("restore"));
        entry(s, MF_STRING, 42, lang::x("import"));
        entry(s, MF_STRING, 43, lang::x("open_backups"));
    });
}
fn number(id: usize, start: usize, list: &[i32]) -> Option<i32> {
    id.checked_sub(start + 1).and_then(|i| list.get(i)).copied()
}
fn change(z: &mut Zone, id: usize) {
    let o = &mut z.options;
    if matches!(id, 1060..=1067 | 1080..=1090) {
        o.desktop_labels = false;
    }
    match id {
        20 => o.locked = !o.locked,
        21 | 22 => o.bottom = id == 22,
        23 => o.centered = !o.centered,
        24..=26 => {
            o.view = [View::Icons, View::List, View::Details][id - 24];
        }
        27..=31 => {
            o.sort = [Sort::Name, Sort::Type, Sort::Created, Sort::Modified, Sort::Manual][id - 27];
            o.descending = false;
        }
        34 => o.grid = !o.grid,
        35 => o.positions.clear(),
        67 => o.alternating_rows = !o.alternating_rows,
        64 => o.collapse_down = None,
        65 | 66 => o.collapse_down = Some(id == 66),
        37 => o.square_corners = !o.square_corners,
        38 => o.desktop_labels = !o.desktop_labels,
        60 => o.no_snap_taskbar = !o.no_snap_taskbar,
        61 => o.no_snap_screen = !o.no_snap_screen,
        62 => o.no_snap_groups = !o.no_snap_groups,
        63 => match o.view {
            View::List => o.list_width = None,
            View::Details => o.manual_details = None,
            View::Icons => {}
        },
        32 => o.descending = !o.descending,
        33 => {
            o.sort = Sort::Size;
            o.descending = false;
        }
        50..=52 => o.align = Some((id - 50) as i32),
        53..=57 => o.column_height = Some([20, 24, 28, 32, 40][id - 53]),
        1000..=1010 => {
            o.icon = number(id, 1000, ICONS);
            o.cell_width = None;
        }
        1020..=1028 => o.gap = number(id, 1020, GAPS),
        1060 => o.font = None,
        1061..=1067 => o.font = Some(FONTS[id - 1061].to_owned()),
        1080..=1090 => o.font_size = number(id, 1080, FONT_SIZES),
        1100..=1110 => o.title_size = number(id, 1100, FONT_SIZES),
        ROLLED_MENU => o.rolled_opacity = None,
        441..=445 => o.rolled_opacity = Some(ROLLED[id - ROLLED_MENU - 1]),
        1200..=1300 => z.opacity = (id - 1200) as u8,
        _ => {}
    }
}
pub fn handle(hwnd: HWND, id: usize) -> bool {
    if (PADDING_MENU..=PADDING_MENU + PADDING.len()).contains(&id) {
        config::set_vertical_padding(number(id, PADDING_MENU, PADDING));
        STORE.with(|store| write(&store.borrow()));
        for h in windows() {
            with(h, |a| {
                a.hover = None;
                a.draw(h);
            });
        }
        return true;
    }
    if (PACE_MENU..PACE_MENU + 12).contains(&id) {
        let (i, j) = ((id - PACE_MENU) / 4, (id - PACE_MENU) % 4);
        // (the third is how it is without a choice)
        let chosen = (j != 2).then_some(PACES[i].1[j]);
        let mut pace = config::pace();
        *[&mut pace.animation, &mut pace.open, &mut pace.close][i] = chosen;
        config::set_pace(pace);
        STORE.with(|store| write(&store.borrow()));
        return true;
    }
    if (SHORTCUT_MENU..=SHORTCUT_MENU + front::OFFERED.len()).contains(&id) {
        let before = config::shortcut();
        config::set_shortcut(id.checked_sub(SHORTCUT_MENU + 1).map(|i| front::OFFERED[i].to_owned()));
        if front::listen() {
            STORE.with(|store| write(&store.borrow()));
        } else {
            config::set_shortcut(before);
            front::listen();
            std::thread::spawn(|| fail(lang::x("shortcut_taken")));
        }
        return true;
    }
    if (40..=43).contains(&id) {
        if let Err(e) = layout_menu(hwnd, id) {
            fail(&e)
        }
        return true;
    }
    let icon = DESKTOP_ICONS.into_iter().find(|entry| entry.0 == id);
    if icon.is_none() && !(20..=38).contains(&id) && !(50..=57).contains(&id) && !(60..=67).contains(&id) && !(1000..=1300).contains(&id) && !(ROLLED_MENU..=ROLLED_MENU + ROLLED.len()).contains(&id) {
        return false;
    }
    with(hwnd, |a| {
        let old_icon = a.layout(scale(hwnd)).icon();
        if id == 31 && a.cfg.options.order.is_empty() {
            a.cfg.options.order = a.items.iter().map(|i| i.path.clone()).collect();
        }
        if let Some((_, path, _)) = icon {
            let shown = shows_icon(&a.cfg, path);
            if a.cfg.folder.is_some() {
                a.cfg.options.set_icon(path, !shown);
            } else if shown {
                // Restore the original only if "Add from desktop" hid it.
                a.release(Path::new(path));
            } else {
                a.cfg.members.push(Member::icon(path.into()));
            }
        } else {
            change(&mut a.cfg, id);
        }
        if (27..=33).contains(&id) {
            a.cfg.options.grid = false;
        }
        if a.cfg.folder.is_some() {
            a.cfg.options.sort_items(&mut a.items)
        }
        a.hover = None;
        a.selected.clear();
        a.press = None;
        if (24..=33).contains(&id) {
            a.scroll = 0;
        }
        if icon.is_some() || old_icon != a.layout(scale(hwnd)).icon() {
            a.watch(hwnd);
        }
        a.save();
        a.draw(hwnd);
    });
    refresh_joins();
    true
}

fn pick_backup(hwnd: HWND, dir: &Path) -> Option<PathBuf> {
    unsafe {
        let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
        d.SetOptions(FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_DONTADDTORECENT).ok()?;
        d.SetTitle(PCWSTR(wide(lang::x("restore_title")).as_ptr())).ok()?;
        let f = wide(dir);
        if let Ok(folder) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(f.as_ptr()), None) {
            let _ = d.SetFolder(&folder);
        }
        d.Show(hwnd).ok()?;
        let p = d.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const _));
        s.map(PathBuf::from)
    }
}
pub(super) fn message(hwnd: HWND, s: &str, style: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    unsafe { MessageBoxW(hwnd, PCWSTR(wide(s).as_ptr()), w!("RustyGroups"), style) }
}
fn layout_menu(hwnd: HWND, id: usize) -> Result<(), String> {
    let dir = config::dir().ok_or_else(|| t().no_appdata.clone())?;
    let backup_dir = dir.join("Backups");
    if id == 43 {
        std::fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
        open(&backup_dir, true);
        return Ok(());
    }
    let current = || STORE.with(|s| s.borrow().zones.iter().map(|(_, z)| z.clone()).collect::<Vec<_>>());
    if id == 40 {
        let path = layouts::backup(&dir, &current())?;
        message(hwnd, &format!("{}\n{}", lang::x("layout_saved"), path.display()), MB_OK | MB_ICONINFORMATION);
        return Ok(());
    }
    let zones = if id == 42 {
        layouts::portals(&layouts::source()?)?
    } else {
        let Some(file) = pick_backup(hwnd, &backup_dir) else { return Ok(()) };
        layouts::restore(&file)?
    };
    let question = lang::x("replace_layout").replace("{count}", &zones.len().to_string());
    if message(hwnd, &question, MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION) != IDYES {
        return Ok(());
    }
    layouts::backup(&dir, &current())?;
    RELOAD.with(|v| v.replace(Some(zones)));
    quit(hwnd);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_labels_preserve_manual_choices_until_changed() {
        let mut z = config::fresh("Sample".into(), Rect { x: 20, y: 20, w: 380, h: 220 });
        change(&mut z, 1063);
        change(&mut z, 1085);
        let previous = z.options.clone();
        change(&mut z, 38);
        assert!(z.options.desktop_labels);
        change(&mut z, 38);
        assert_eq!(z.options, previous);
        change(&mut z, 38);
        change(&mut z, 1086);
        assert!(!z.options.desktop_labels);
        assert_eq!(z.options.font_size, Some(14));
    }

    #[test]
    fn lock_and_anchor_are_independent_and_do_not_change_bounds() {
        let mut z = config::fresh("Sample".into(), Rect { x: -500, y: 780, w: 375, h: 249 });
        let r = z.rect();
        change(&mut z, 20);
        change(&mut z, 22);
        assert!(z.options.locked && z.options.bottom);
        change(&mut z, 21);
        assert!(z.options.locked && !z.options.bottom);
        change(&mut z, 20);
        assert!(!z.options.locked);
        assert_eq!(z.rect(), r);
    }
}

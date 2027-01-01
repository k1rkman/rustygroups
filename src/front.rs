//! The zones above the programs for a moment: a shortcut brings them up, all open. The same shortcut, Escape, a click elsewhere,
//! another program coming to the front or opening an item sends them back to the desktop.
use super::*;

static UP: AtomicBool = AtomicBool::new(false);
const SHORTCUT: i32 = 1;
const ESCAPE: i32 = 2;
/// Offered in the menu; `config.json` takes others.
pub const OFFERED: [&str; 4] = ["Ctrl+Alt+G", "Ctrl+Alt+D", "Ctrl+Alt+Space", "Ctrl+Shift+F12"];

thread_local! {
    static WATCH: Cell<usize> = const { Cell::new(0) };
    static DOWN: Cell<bool> = const { Cell::new(false) };
    static ESCAPES: Cell<bool> = const { Cell::new(false) };
}

pub fn up() -> bool {
    UP.load(Ordering::Relaxed)
}

/// "Ctrl+Alt+G": one key and, but for the function keys, Ctrl, Alt or Win with it.
fn parse(s: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let (mut with, mut key) = (HOT_KEY_MODIFIERS(0), None);
    for part in s.split('+').map(|p| p.trim().to_ascii_lowercase()) {
        match part.as_str() {
            "ctrl" => with |= MOD_CONTROL,
            "alt" => with |= MOD_ALT,
            "shift" => with |= MOD_SHIFT,
            "win" => with |= MOD_WIN,
            _ if key.is_some() => return None,
            "space" => key = Some(VK_SPACE.0 as u32),
            p => {
                let b = p.as_bytes();
                key = Some(if b.len() == 1 && b[0].is_ascii_alphanumeric() {
                    b[0].to_ascii_uppercase() as u32
                } else {
                    let n: u32 = p.strip_prefix('f')?.parse().ok().filter(|n| (1..=24).contains(n))?;
                    VK_F1.0 as u32 + n - 1
                });
            }
        }
    }
    let key = key?;
    let function = (VK_F1.0 as u32..=VK_F24.0 as u32).contains(&key);
    (function || with.0 & (MOD_CONTROL | MOD_ALT | MOD_WIN).0 != 0).then_some((with, key))
}

/// Listens for the shortcut of the settings, and no longer for an earlier one. False when it cannot be had.
pub fn listen() -> bool {
    unsafe {
        let _ = UnregisterHotKey(None, SHORTCUT);
        let Some(text) = config::shortcut() else { return true };
        parse(&text).is_some_and(|(with, key)| RegisterHotKey(None, SHORTCUT, with | MOD_NOREPEAT, key).is_ok())
    }
}

pub fn pressed(id: WPARAM) {
    if id.0 as i32 == SHORTCUT && !up() {
        raise();
    } else {
        lower();
    }
}

/// The user is in the middle of something with a zone: a menu, a name, a drag.
fn busy() -> bool {
    ZONES.with(|z| {
        z.try_borrow()
            .map_or(true, |z| z.iter().any(|a| a.menu || a.edit.is_some() || a.press.is_some() || a.addon_menu.is_some() || a.drop))
    })
}

fn escape(on: bool) {
    if ESCAPES.replace(on) != on {
        unsafe {
            let _ = if on { RegisterHotKey(None, ESCAPE, MOD_NOREPEAT, VK_ESCAPE.0 as u32) } else { UnregisterHotKey(None, ESCAPE) };
        }
    }
}

fn clicked() -> bool {
    let (mut down, mut since) = (false, false);
    for key in [VK_LBUTTON, VK_RBUTTON] {
        let s = unsafe { GetAsyncKeyState(key.0 as i32) };
        down |= s < 0;
        since |= s & 1 != 0;
    }
    !DOWN.replace(down) && (down || since)
}

fn raise() {
    UP.store(true, Ordering::Relaxed);
    for h in windows() {
        with(h, |a| {
            a.peek = true;
            a.linger = 0;
            a.left = None;
            a.draw(h);
        });
        settle(h);
        unsafe { SetTimer(h, TIMER_AWAY, AWAY_LOOK, None) };
    }
    clicked();
    escape(true);
    WATCH.set(unsafe { SetTimer(None, 0, 50, Some(watch)) });
}

pub fn lower() {
    if !UP.swap(false, Ordering::Relaxed) {
        return;
    }
    escape(false);
    unsafe {
        let _ = KillTimer(None, WATCH.take());
    }
    for h in windows() {
        with(h, |a| {
            a.peek = false;
            a.draw(h);
        });
        settle(h);
    }
}

/// Another program came to the front.
pub fn other() {
    if !busy() {
        lower();
    }
}

unsafe extern "system" fn watch(_: HWND, _: u32, _: usize, _: u32) {
    if !up() {
        return;
    }
    let (busy, clicked) = (busy(), clicked());
    // (an open menu or name box has its own Escape)
    escape(!busy);
    let mut pid = 0;
    GetWindowThreadProcessId(WindowFromPoint(cursor()), Some(&mut pid));
    if clicked && !busy && pid != std::process::id() {
        lower();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_is_one_key_with_ctrl_alt_or_win() {
        assert_eq!(parse("Ctrl+Alt+G"), Some((MOD_CONTROL | MOD_ALT, 'G' as u32)));
        assert_eq!(parse(" win + shift + 7 "), Some((MOD_WIN | MOD_SHIFT, '7' as u32)));
        assert_eq!(parse("F9"), Some((HOT_KEY_MODIFIERS(0), VK_F9.0 as u32)));
        assert!(OFFERED.iter().all(|s| parse(s).is_some()));
        // a plain letter would be taken from every program
        for bad in ["", "G", "Shift+G", "Space", "Ctrl", "Ctrl+", "Ctrl+G+H", "Ctrl+F25", "Ctrl+F0", "Ctrl+ă", "Ctrl+Esc"] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}

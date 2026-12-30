<img src="assets/rustygroups-256.png" width="96" alt="">

# RustyGroups

Named zones on the Windows desktop that group its icons, or show a folder. Made as an add-on for
[rustyfiles](https://github.com/gelenmedya/rustyfiles): a separate program whose zones stay just above the desktop that rustyfiles (or
Explorer) draws and under every other window, also after Win+D.

[Română](README.ro.md) · [简体中文](README.zh-CN.md)

![Four zones on a desktop](assets/zones.png)

In rustyfiles' look, here HyperGlass in its dark theme and Acrylic in its light one:

![Zones with HyperGlass and with Acrylic](assets/look.png)

## Use

- **Move:** drag the title. Near an edge of the screen or another zone it sticks; drag further and it comes free.
  **Size:** drag the edges. The width stops at whole columns, one at least.
- **Add:** drag icons from the desktop into the zone. The files **stay in the Desktop folder**; the zone only hides them on the desktop
  (the attributes "hidden" and "system"), so they do not show twice.
- **This PC, the Recycle Bin and the shortcuts of all users:** right click › Add from the desktop. (rustyfiles does not let them be
  dragged off its desktop.) System icons are hidden with Windows' own "Desktop icon settings". Shortcuts in `C:\Users\Public\Desktop`
  need the administrator's consent once, which gives your account only the right to change their attributes.
- **Order:** drag an icon to another place in the zone; a blue line shows where it goes. A zone that shows a folder is in
  alphabetical order.
- **Take out:** drag the icon back to the desktop, or right click › Remove from zone.
- **Thumbnails:** pictures, and other files Windows has a thumbnail for, show it; the icon comes first. Files that are only in the cloud
  keep their icon, so that nothing is downloaded, and so do folders, shortcuts and programs.
- **Open:** double click. Folders open in rustyfiles.
- **More zones:** right click › New zone. Icons can be dragged from one zone to another. Deleting a zone shows its files on the desktop
  again; the last zone cannot be deleted.
- **Rename, Opacity:** right click. Opacity changes the background only.
- **Roll up to the title:** double click the title. A rolled up zone opens while the pointer is on it.
- **Hide until the pointer is over it:** only a faint outline stays. If you forgot where a zone is, start the program again: it shows for
  a few seconds.
- **Show a folder…:** the zone shows a folder instead; what you drop on it then is **moved** into that folder (copied with Ctrl).
- **Start with Windows:** right click. Off until you turn it on.
- **Look:** the zones follow rustyfiles while they run (its `look.json`): theme and colours, accent, window material (Mica, Mica Alt,
  Acrylic, Solid, HyperGlass), font and text size. Without that file they take the theme and the material from rustyfiles' settings, else
  the theme from Windows. The opacity of each zone is your own; at 100 % the material shows best.
- **Language:** right click. English, German, Korean, Romanian and Simplified Chinese are built in. Automatic follows rustyfiles, then Windows.

### Language packs

Choose **Language → 简体中文** to save `"language": "zh-CN"` in `config.json`. Existing zone titles stay as you named them.
To add a language, create `%APPDATA%\rustygroups\languages` and copy [en.json](languages/en.json) into it.
Name the copy after the language tag (for instance, `fr.json`). Translate the values, including the
menu label `name`. Keep all keys and both `{title}` and `{count}` in `confirm_delete`. Save as UTF-8 and restart RustyGroups.
A valid pack with the same tag replaces its built-in translation. Invalid packs are skipped and logged to `rustygroups.log`.

## What it leaves on your PC

Settings are in `%APPDATA%\rustygroups\config.json`. It uses no network and does not update itself.

With HyperGlass, the zones bend a live picture of the screen, as rustyfiles' own windows do. That picture is only drawn, never kept or sent.
The glass rests while nothing happens to a zone. Before Windows 11 24H2, zones with glass may be missing from screenshots.

When it closes, also with Windows, everything it hid is shown on the desktop again. After it was ended by force, start it again or run
`rustygroups.exe --quit`. `rustygroups.exe --uninstall`, which rustyfiles runs on Remove, also takes away the start with Windows. The
settings stay, and so does the right given on shortcuts of all users.

Grouped files stay out of sight with "show hidden files" on; only "show protected operating system files" shows them, dimmed. A shortcut
of all users is hidden for every user of the PC while it is in a zone.

## Build

With Rust's `x86_64-pc-windows-gnu` toolchain and a `dlltool` on the PATH, which HyperGlass needs. Without MinGW, the small one here does
(`package.ps1` makes it when there is none): `cargo build --release --manifest-path tools/dlltool/Cargo.toml`, then add
`tools/dlltool/target/release` to the PATH.

```powershell
cargo test
.\package.ps1
```

`package.ps1` makes the zip and `dist\addons.local.json`, a list to try the add-on with (rustyfiles' `RUSTYFILES_ADDONS_MANIFEST`).
Releases are built by [the workflow](.github/workflows/release.yml) from a tag.

RustyGroups is an independent project, not affiliated with Microsoft, Stardock or any other maker of desktop software.

## License

MIT. HyperGlass is rustyfiles' own, also MIT: see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

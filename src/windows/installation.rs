//! Resolve only the two supported Gold editions. Never run the DOS executable.
use super::{config_dir, message};
use coloniae::assets::Edition;
use std::{
    env,
    ffi::OsString,
    fs,
    io::{self, Write},
    os::windows::ffi::OsStringExt,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    System::{Com::*, Registry::*},
    UI::Shell::*,
};

const HELP: &str = "Select the Gold 1.51 folder containing S2.EXE, DATA and GFX.\nBitte den Gold-Ordner mit S2.EXE, DATA und GFX wählen.";

fn validate(root: &Path) -> Result<(), String> {
    let edition = Edition::detect(root).map_err(|e| {
        format!(
            "{}\n{e}\nUse German Gold or English GOG Gold 1.51.\n{HELP}",
            root.display()
        )
    })?;
    let text = match edition {
        Edition::German => "DATA/TXT/ONGAME.GER",
        Edition::English => "DATA/TXT/ONGAME.ENG",
    };
    for file in [text, "DATA/MAPS/MISS200.WLD", "GFX/PICS/SETUP010.LBM"] {
        if !root.join(file).is_file() {
            return Err(format!(
                "Missing / Fehlt: {}\n{HELP}",
                root.join(file).display()
            ));
        }
    }
    Ok(())
}

fn gog(hive: HKEY, view: u32) -> Option<PathBuf> {
    let mut buf = vec![0u16; 32768];
    let mut bytes = (buf.len() * 2) as u32;
    // SAFETY: read a bounded string from a predefined registry hive.
    let status = unsafe {
        RegGetValueW(
            hive,
            windows_sys::w!(r"SOFTWARE\GOG.com\Games\1207658786"),
            windows_sys::w!("path"),
            RRF_RT_REG_SZ | view,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    (status == 0).then(|| from_wide(&buf))
}

fn from_wide(buf: &[u16]) -> PathBuf {
    OsString::from_wide(&buf[..buf.iter().position(|&x| x == 0).unwrap_or(buf.len())]).into()
}

fn candidates(file: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if fs::symlink_metadata(file).is_ok_and(|m| m.is_file() && m.len() <= 131072) {
        if let Ok(path) = fs::read_to_string(file) {
            paths.push(PathBuf::from(path.trim_end_matches(['\r', '\n'])));
        }
    }
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for view in [RRF_SUBKEY_WOW6432KEY, RRF_SUBKEY_WOW6464KEY] {
            paths.extend(gog(hive, view));
        }
    }
    let mut bases = vec![PathBuf::from(r"C:\GOG Games"), PathBuf::from(r"C:\Games")];
    if let Some(home) = env::var_os("USERPROFILE") {
        bases.push(PathBuf::from(home).join("Games"));
    }
    for base in ["ProgramFiles(x86)", "ProgramFiles"]
        .into_iter()
        .filter_map(env::var_os)
        .map(PathBuf::from)
    {
        bases.push(base.join(r"GOG Galaxy\Games"));
        bases.push(base.join("GOG.com"));
    }
    for base in bases {
        for name in [
            "The Settlers 2 GOLD",
            "The Settlers 2 Gold Edition",
            "The Settlers II Gold Edition",
            "Settlers 2 Gold",
            "Siedler2",
            "Settlers2",
        ] {
            paths.push(base.join(name));
        }
    }
    paths
}

fn choose() -> io::Result<Option<PathBuf>> {
    let title: Vec<_> = HELP.encode_utf16().chain([0]).collect();
    let mut buf = vec![0u16; 32768];
    // SAFETY: modal shell dialog on this STA thread. Free the shell item
    // with its COM allocator and balance every successful initialization.
    unsafe {
        let status = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32);
        if status < 0 {
            return Err(io::Error::other(
                "Cannot open folder selector. Use --data DIR.",
            ));
        }
        let info = BROWSEINFOW {
            lpszTitle: title.as_ptr(),
            ulFlags: BIF_RETURNONLYFSDIRS
                | BIF_NEWDIALOGSTYLE
                | BIF_EDITBOX
                | BIF_NONEWFOLDERBUTTON,
            ..Default::default()
        };
        let item = SHBrowseForFolderW(&info);
        let result = if item.is_null() {
            Ok(None)
        } else {
            let ok = SHGetPathFromIDListEx(item, buf.as_mut_ptr(), buf.len() as u32, 0);
            CoTaskMemFree(item.cast());
            if ok != 0 {
                Ok(Some(from_wide(&buf)))
            } else {
                Err(io::Error::other(HELP))
            }
        };
        CoUninitialize();
        result
    }
}

fn remember(file: &Path, root: &Path) -> io::Result<()> {
    let dir = coloniae::sim::replay::save::state_directory(file.parent().unwrap(), root)?;
    let tmp = dir.join(format!(".installation-{}.tmp", std::process::id()));
    let mut out = coloniae::storage::private_file().open(&tmp)?;
    let result = (|| {
        out.write_all(
            root.to_str()
                .ok_or_else(|| io::Error::other("Invalid folder name"))?
                .as_bytes(),
        )?;
        out.sync_all()?;
        drop(out);
        fs::rename(&tmp, file)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn resolve(
    explicit: Option<PathBuf>,
    interactive: bool,
) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    if let Some(path) = explicit {
        validate(&path)?;
        return Ok(Some(path));
    }
    let file = config_dir()
        .ok_or("Missing LOCALAPPDATA")?
        .join("installation.txt");
    if let Some(path) = candidates(&file)
        .into_iter()
        .find(|p| p.is_absolute() && validate(p).is_ok())
    {
        return Ok(Some(path));
    }
    if !interactive {
        return Err(format!("{HELP}\nUse --data DIR or S2_DATA.").into());
    }
    while let Some(path) = choose()? {
        match validate(&path) {
            Err(e) => message(&e),
            Ok(()) => {
                // A plausible folder can still be a partial installation.
                // Do not persist it unless the actual Gold menu can open.
                if let Err(e) = coloniae::render::Startup::localized(
                    &path,
                    coloniae::assets::Language::installed(&path),
                ) {
                    message(&format!(
                        "Incomplete Gold installation / Unvollständige Installation.\n{e}\n{HELP}"
                    ));
                    continue;
                }
                remember(&file, &path)?;
                return Ok(Some(path));
            }
        }
    }
    Ok(None)
}

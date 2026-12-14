//! Windows: bank files (`.ritmoj`, the icon with a bank badge) and module files (`.ritmom`, the icon with a
//! sound-module badge) shown with their icons and opened in this app on a
//! double-click. The standalone app links them to itself for the current user each time it
//! starts (HKEY_CURRENT_USER\Software\Classes, no administrator rights), so moving the program
//! just moves the link with it on its next start. The plugins can't do this: they have no
//! program of their own to open.

#[cfg(windows)]
pub fn register_bank_files() {
    use windows_sys::Win32::System::Registry::{RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ};
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

    let Ok(exe) = std::env::current_exe() else { return };
    let exe = exe.to_string_lossy().to_string();
    let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let ext = format!(".{}", ritmo6_core::bank::BANK_EXTENSION);
    let mext = format!(".{}", ritmo6_core::bank::MODULE_EXTENSION);
    // banks: the icon with a bank badge (id 3); modules: the icon with a sound-module badge (id 2)
    let entries: [(String, String); 8] = [
        (format!("Software\\Classes\\{ext}"), "Ritmo6.Bank".into()),
        ("Software\\Classes\\Ritmo6.Bank".into(), "Ritmo-6 bank".into()),
        ("Software\\Classes\\Ritmo6.Bank\\DefaultIcon".into(), format!("\"{exe}\",-3")),
        ("Software\\Classes\\Ritmo6.Bank\\shell\\open\\command".into(), format!("\"{exe}\" \"%1\"")),
        (format!("Software\\Classes\\{mext}"), "Ritmo6.Module".into()),
        ("Software\\Classes\\Ritmo6.Module".into(), "Ritmo-6 module sound".into()),
        ("Software\\Classes\\Ritmo6.Module\\DefaultIcon".into(), format!("\"{exe}\",-2")),
        ("Software\\Classes\\Ritmo6.Module\\shell\\open\\command".into(), format!("\"{exe}\" \"%1\"")),
    ];
    let mut changed = false;
    for (key, value) in entries.iter() {
        let k = w(key);
        // read what is there: nothing to do when it is already right
        let mut buf = [0u16; 1024];
        let mut size = (buf.len() * 2) as u32;
        let now = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), std::ptr::null(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut size)
        };
        if now == 0 {
            let n = (size as usize / 2).saturating_sub(1).min(buf.len());
            if String::from_utf16_lossy(&buf[..n]) == *value {
                continue;
            }
        }
        let v = w(value);
        unsafe {
            RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), std::ptr::null(), REG_SZ, v.as_ptr().cast(), (v.len() * 2) as u32);
        }
        changed = true;
    }
    if changed {
        // Explorer shows the new icon at once
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
    }
}

#[cfg(not(windows))]
pub fn register_bank_files() {}

/// A Ritmo-6 file given to the program on its command line (a double-click on a `.ritmoj` or
/// `.ritmom`, or an older `.json` dropped on the program).
pub fn ritmo_file_argument(args: &[String]) -> Option<std::path::PathBuf> {
    args.iter().skip(1).map(std::path::PathBuf::from).find(|p| {
        let e = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
        (e == ritmo6_core::bank::BANK_EXTENSION || e == ritmo6_core::bank::MODULE_EXTENSION || e == "json") && p.is_file()
    })
}

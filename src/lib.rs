//! kit & rbx interface, a program of its own: it only reads what kit's hub and rbx write down. Whatever happens to it, no job hears of it.
#![cfg_attr(not(windows), allow(dead_code))]
#[cfg(windows)]
mod aloud;
mod camera;
mod data;
#[cfg(windows)]
mod film;
mod line;
mod op;
mod phone;
mod pick;
mod town;
mod view;
#[cfg(windows)]
mod win;
#[cfg(windows)]
mod world;

/// Opens the window, and comes back when it is closed. `--shot <file>` draws it into a picture instead.
#[cfg(windows)]
pub fn open() {
    use std::ffi::OsString;
    use std::path::PathBuf;
    let flag = |name: &str| std::env::args_os().skip_while(|a| a != name).nth(1);
    let text = |name: &str| flag(name).map(|v| v.to_string_lossy().into_owned());
    let set = |name: &str| std::env::var_os(name).filter(|d| !d.is_empty()).map(PathBuf::from);
    // As kit itself finds it (src/folder.rs).
    let home = flag("--home")
        .map(PathBuf::from)
        .or_else(|| set("KIT_HOME"))
        .or_else(|| Some(set("LOCALAPPDATA")?.join("kit-jobs")));

    if let Some(file) = flag("--shot") {
        let done = (|| {
            let number = |t: &str| t.parse::<f32>().ok().filter(|n| *n > 0.0 && *n <= 10_000.0);
            let size = match text("--size") {
                Some(t) => t.split_once('x').and_then(|(w, h)| Some((number(w)?, number(h)?))),
                None => Some(win::SIZE),
            };
            let scale = text("--scale").map_or(Some(1.5), |t| number(&t));
            let (Some(size), Some(scale)) = (size, scale) else {
                return Err("--size is like 1180x760, --scale like 1.5".to_string());
            };
            let home = home.ok_or("neither KIT_HOME nor LOCALAPPDATA is set")?;
            let page = text("--page").unwrap_or_default();
            win::shot(home, file.as_ref(), &page, size, scale).map_err(|e| e.to_string())
        })();
        // No message box here: whoever takes pictures has nobody to click it away.
        if let Err(e) = done {
            eprintln!("kit & rbx interface: {e}");
            std::process::exit(1);
        }
        return;
    }

    // Half a window is worse than none: whichever thread falls, all of it goes.
    std::panic::set_hook(Box::new(|e| {
        win::tell(&format!("kit & rbx interface has to close.\n\n{e}"));
        std::process::abort()
    }));
    let count = std::env::args_os().any(|a| a == OsString::from("--count"));
    let done = match home {
        Some(home) => win::run(home, count).map_err(|e| e.to_string()),
        None => Err("Neither KIT_HOME nor LOCALAPPDATA is set.".into()),
    };
    if let Err(e) = done {
        win::tell(&format!("kit & rbx interface could not open its window.\n\n{e}"));
        std::process::exit(1);
    }
}

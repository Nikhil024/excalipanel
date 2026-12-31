//! Whether the computer is set to show fewer animations.

/// Asks the computer. Nothing if it doesn't say.
#[cfg(windows)]
pub fn wants_less() -> Option<bool> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: i32 = 1;
    // SAFETY: it writes one BOOL to where this points
    let done = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    (done != 0).then_some(on == 0)
}

/// The desktops' own service for programs has it, if there's one. That also works from within a container such as Flatpak.
#[cfg(not(any(windows, target_arch = "wasm32")))]
pub fn wants_less() -> Option<bool> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let ask = |space: &str, key: &str| {
        let mut c = Command::new("gdbus");
        c.args(["call", "--session", "--timeout", "1", "--dest", "org.freedesktop.portal.Desktop", "--object-path", "/org/freedesktop/portal/desktop"]);
        c.args(["--method", "org.freedesktop.portal.Settings.Read", space, key]).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped());
        said(c)
    };
    fn said(mut c: Command) -> Option<String> {
        let mut child = c.spawn().ok()?;
        let mut s = String::new();
        child.stdout.take()?.read_to_string(&mut s).ok()?;
        child.wait().ok()?.success().then_some(s)
    }
    let settings = || {
        let mut c = Command::new("gsettings");
        c.args(["get", "org.gnome.desktop.interface", "enable-animations"]).stdin(Stdio::null()).stderr(Stdio::null()).stdout(Stdio::piped());
        said(c)
    };
    let less = ask("org.freedesktop.appearance", "reduced-motion").and_then(|s| read(&s, "1", "0"));
    let on = || ask("org.gnome.desktop.interface", "enable-animations").or_else(settings).and_then(|s| read(&s, "false", "true"));
    less.or_else(on).filter(|less| *less || kde() != Some(true)).or_else(kde)
}

/// KDE has a speed for all animations, and none is as fast as can be.
#[cfg(not(any(windows, target_arch = "wasm32")))]
fn kde() -> Option<bool> {
    let home = std::env::var_os("XDG_CONFIG_HOME").map(std::path::PathBuf::from).or_else(|| Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    read_kde(&std::fs::read_to_string(home.join("kdeglobals")).ok()?)
}

#[cfg(any(test, not(any(windows, target_arch = "wasm32"))))]
fn read_kde(s: &str) -> Option<bool> {
    let part = s.lines().map(str::trim).skip_while(|l| *l != "[KDE]").skip(1).take_while(|l| !l.starts_with('['));
    let speed = part.filter_map(|l| l.strip_prefix("AnimationDurationFactor=")).next()?;
    speed.trim().parse::<f64>().ok().map(|n| n == 0.0)
}

/// What an answer such as `(<<uint32 1>>,)` or `false` says.
#[cfg(any(test, not(any(windows, target_arch = "wasm32"))))]
fn read(s: &str, less: &str, all: &str) -> Option<bool> {
    let word = s.trim_matches(|c: char| !c.is_ascii_alphanumeric()).rsplit(|c: char| !c.is_ascii_alphanumeric()).next()?;
    if word == less { Some(true) } else { (word == all).then_some(false) }
}

#[cfg(target_arch = "wasm32")]
pub fn wants_less() -> Option<bool> {
    let list = web_sys::window()?.match_media("(prefers-reduced-motion: reduce)").ok()??;
    Some(list.matches())
}

#[cfg(test)]
mod tests {
    use super::{read, read_kde};

    #[test]
    fn answers_are_read() {
        assert_eq!(read("(<<uint32 1>>,)\n", "1", "0"), Some(true));
        assert_eq!(read("(<<uint32 0>>,)\n", "1", "0"), Some(false));
        assert_eq!(read("(<<false>>,)\n", "false", "true"), Some(true));
        assert_eq!(read("true\n", "false", "true"), Some(false));
        assert_eq!(read("", "false", "true"), None);
        assert_eq!(read("No such key", "false", "true"), None);
        assert_eq!(read_kde("[General]\nx=1\n[KDE]\nAnimationDurationFactor=0\n"), Some(true));
        assert_eq!(read_kde("[KDE]\nAnimationDurationFactor=0.5\n"), Some(false));
        assert_eq!(read_kde("[Other]\nAnimationDurationFactor=0\n"), None);
    }
}

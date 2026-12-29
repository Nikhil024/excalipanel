//! What this app is called, and where it keeps its things. Excalipanel is a fork of Excalidraw RS, and both can be on the
//! same computer: whatever one writes to has to be the app's own, so the names of it all come from here.
//!
//! `docs/identity.md` has the whole list, with what deliberately is as in Excalidraw RS.

use serde_json::Value;
use std::path::Path;

/// What people see.
pub const NAME: &str = "Excalipanel";
/// The program, the folder with the settings, the window's class, and so on.
pub const ID: &str = "excalipanel";
pub const REPOSITORY: &str = "https://github.com/Nikhil024/excalipanel";

/// The app this one was made from.
pub const UPSTREAM: &str = "Excalidraw RS";
pub const UPSTREAM_ID: &str = "excalidraw-rs";
pub const UPSTREAM_REPOSITORY: &str = "https://github.com/Venom-a/excalidraw-rs";

/// Where the newest release of the fork is described. Updates are off as long as it's nothing: nobody has made and checked
/// releases yet. To turn them on: `Some("https://api.github.com/repos/Nikhil024/excalipanel/releases/latest")`.
pub const CHANNEL: Option<&str> = None;

/// Begins with a copy of what somebody has set in Excalidraw RS, the first time this app starts. Nothing in `theirs` is
/// changed. Left out are API keys, which are locked with a key of the other app, and unsaved work, which that app still
/// brings back itself. Gives whether there was something to copy.
pub fn begin_with(theirs: &Path, ours: &Path) -> bool {
    if ours.exists() || !theirs.is_dir() {
        return false;
    }
    // it only gets its name once it's whole
    let new = ours.with_file_name(format!("{ID}.new-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&new);
    let done = copy(theirs, &new).and_then(|some| if some { std::fs::rename(&new, ours).map(|()| true) } else { Ok(false) });
    let _ = std::fs::remove_dir_all(&new);
    done.unwrap_or_else(|e| {
        eprintln!("the settings of {UPSTREAM} couldn't be copied: {e}");
        false
    })
}

fn copy(theirs: &Path, new: &Path) -> std::io::Result<bool> {
    let mut some = false;
    crate::app::private_dir(new)?;
    if let Some(mut v) = std::fs::read_to_string(theirs.join("settings.json")).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) {
        if let Some(ai) = v.get_mut("ai").and_then(Value::as_object_mut) {
            ai.remove("keys");
        }
        if let Some(o) = v.as_object_mut() {
            // what the other one opens after its update
            o.remove("reopen");
        }
        std::fs::write(new.join("settings.json"), v.to_string())?;
        some = true;
    }
    // what was opened and pinned, from when builds of the fork still had that folder
    if theirs.join("projects.json").is_file() {
        std::fs::copy(theirs.join("projects.json"), new.join("projects.json"))?;
        some = true;
    }
    if theirs.join("library").is_dir() {
        copy_all(&theirs.join("library"), &new.join("library"))?;
        some = true;
    }
    Ok(some)
}

fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    crate::app::private_dir(to)?;
    for f in std::fs::read_dir(from)?.flatten() {
        let kind = f.file_type()?;
        // a link could lead anywhere, also around in circles
        if kind.is_dir() {
            copy_all(&f.path(), &to.join(f.file_name()))?;
        } else if kind.is_file() {
            std::fs::copy(f.path(), to.join(f.file_name()))?;
        }
    }
    Ok(())
}

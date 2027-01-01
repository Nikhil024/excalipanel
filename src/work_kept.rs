//! Sessions of agents that work on files of this computer. They're in the folder of the app and not in the project's file, as that would change
//! every few minutes by them, and as nobody else who has it can do anything with who works on it here. The app and the command line share them.

use crate::architecture::work::{self, Work};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// More than that isn't read. As many sessions as there can be, each as long as it can be, are less.
const LARGEST: u64 = 64 << 20;
const DAY: i64 = 24 * 60 * 60 * 1000;

/// Where they are, below the folder of the app.
pub fn folder(data_dir: &Path) -> PathBuf {
    data_dir.join("agents")
}

/// A name for a file that says nothing and can't lead anywhere, whatever the id of a project is.
fn print(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().take(16).map(|b| format!("{b:02x}")).collect()
}

fn file_of(data_dir: &Path, project: &str) -> PathBuf {
    folder(data_dir).join(format!("{}.json", print(project)))
}

fn parsed<T: for<'a> Deserialize<'a>>(path: &Path) -> Vec<T> {
    if std::fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= LARGEST) {
        // what can't be read is as good as none: it's only about now
        return std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    }
    vec![]
}

/// The sessions of a project, the last one first.
pub fn read(data_dir: &Path, project: &str) -> Vec<Work> {
    let mut all: Vec<Work> = parsed(&file_of(data_dir, project));
    all.sort_by(|a, b| b.begun.cmp(&a.begun).then_with(|| a.id.cmp(&b.id)));
    all
}

/// Tells whether there's something new.
pub fn stamp(data_dir: &Path, project: &str) -> Option<(SystemTime, u64)> {
    let m = std::fs::metadata(file_of(data_dir, project)).ok()?;
    Some((m.modified().ok()?, m.len()))
}

/// Does something while nobody else does, or says that it can't.
pub fn alone<T>(data_dir: &Path, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let dir = folder(data_dir);
    let no = |e: std::io::Error| format!("The folder for sessions can't be used: {e}");
    crate::app::private_dir(data_dir).and_then(|()| crate::app::private_dir(&dir)).map_err(no)?;
    let lock = std::fs::File::create(dir.join("lock")).map_err(no)?;
    let mut waited = 0;
    while let Err(e) = lock.try_lock() {
        match e {
            std::fs::TryLockError::WouldBlock if waited < 40 => waited += 1,
            std::fs::TryLockError::WouldBlock => return Err("Another program has the sessions. Try again in a moment.".into()),
            std::fs::TryLockError::Error(e) => return Err(no(e)),
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    f()
}

/// Changes the sessions of a project. Nothing is written if it can't be done.
pub fn change<T>(data_dir: &Path, project: &str, now: i64, f: impl FnOnce(&mut Vec<Work>) -> Result<T, String>) -> Result<T, String> {
    alone(data_dir, || {
        let mut all: Vec<Work> = read(data_dir, project).into_iter().map(|w| w.by_now(now)).collect();
        let out = f(&mut all)?;
        work::thin(&mut all, now);
        written(&file_of(data_dir, project), &all)?;
        Ok(out)
    })
}

fn written(path: &Path, v: &impl Serialize) -> Result<(), String> {
    let b = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    crate::app::write_file(path, &b).map_err(|e| format!("The sessions can't be kept: {e}"))
}

// -------------------------------------------------------- which one goes on in a folder

/// A session that was begun in a folder from the command line.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Here {
    pub session: String,
    /// What it's in: a project, or a landscape of a server.
    pub of: String,
    folder: String,
    begun: i64,
}

fn here_file(data_dir: &Path) -> PathBuf {
    folder(data_dir).join("here.json")
}

fn place(dir: &Path) -> String {
    print(&std::fs::canonicalize(dir).unwrap_or_else(|_| dir.into()).to_string_lossy())
}

/// The sessions that were begun in a folder and haven't ended there, the last one first.
pub fn here(data_dir: &Path, dir: &Path, of: &str) -> Vec<String> {
    let (all, folder): (Vec<Here>, _) = (parsed(&here_file(data_dir)), place(dir));
    all.into_iter().rev().filter(|h| h.folder == folder && h.of == of).map(|h| h.session).collect()
}

/// Notes that one began in a folder, or that it ended.
pub fn note_here(data_dir: &Path, dir: &Path, of: &str, session: &str, goes_on: bool, now: i64) -> Result<(), String> {
    alone(data_dir, || {
        let mut all: Vec<Here> = parsed(&here_file(data_dir));
        all.retain(|h| h.session != session && now.saturating_sub(h.begun) < 2 * DAY);
        if goes_on {
            all.push(Here { session: session.into(), of: of.into(), folder: place(dir), begun: now });
        }
        written(&here_file(data_dir), &all)
    })
}

/// Whether the same was told about something in the last hour. If not, it's noted that it is now.
pub fn is_told(data_dir: &Path, about: &str, text: &str, now: i64) -> bool {
    const HOUR: i64 = 60 * 60 * 1000;
    let (file, key, what) = (folder(data_dir).join("told.json"), print(about), print(text));
    alone(data_dir, || {
        let mut all: Vec<(String, String, i64)> = parsed(&file);
        all.retain(|x| now.saturating_sub(x.2) < HOUR);
        if all.iter().any(|x| x.0 == key && x.1 == what) {
            return Ok(true);
        }
        all.retain(|x| x.0 != key);
        all.push((key, what, now));
        let more = all.len().saturating_sub(1000);
        all.drain(..more);
        written(&file, &all).map(|()| false)
    }).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_leads_nowhere_else() {
        let d = std::env::temp_dir().join("excalipanel-work-kept");
        for id in ["../../x", "/etc/passwd", "a\0b", "", "\\\\server\\share", "C:\\x"] {
            let f = file_of(&d, id);
            assert!(f.parent() == Some(folder(&d).as_path()) && f.file_stem().is_some_and(|s| s.len() == 32), "{id:?}");
        }
    }

    #[test]
    fn two_at_once_lose_nothing() {
        let d = std::env::temp_dir().join(format!("excalipanel-work-{}", std::process::id()));
        std::thread::scope(|s| {
            for t in 0..4 {
                let d = &d;
                s.spawn(move || {
                    for i in 0..10 {
                        let w = Work { id: format!("{t}-{i}"), agent: "a".into(), task: "b".into(), begun: 5, beat: 5, ..Default::default() };
                        change(d, "p", 5, |all| { all.push(w); Ok(()) }).unwrap();
                    }
                });
            }
        });
        assert_eq!(read(&d, "p").len(), 40);
        // what somebody broke is as good as none, and is mended by the next one
        std::fs::write(file_of(&d, "p"), "[{\"id\"").unwrap();
        assert!(read(&d, "p").is_empty());
        change(&d, "p", 5, |all| { all.push(Work { id: "x".into(), ..Default::default() }); Ok(()) }).unwrap();
        assert_eq!(read(&d, "p").len(), 1);
        note_here(&d, &d, "file:p", "x", true, 5).unwrap();
        note_here(&d, &d, "file:p", "y", true, 5).unwrap();
        assert_eq!((here(&d, &d, "file:p"), here(&d, &d, "file:q").len()), (vec!["y".to_string(), "x".into()], 0));
        note_here(&d, &d, "file:p", "y", false, 5).unwrap();
        assert_eq!(here(&d, &d, "file:p"), ["x"]);
        std::fs::remove_dir_all(&d).unwrap();
    }
}

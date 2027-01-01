//! Finds the model and the code that something is about.

use super::{Around, Ask, Place, Result, bad_file, server, told, wrongly};
use excalidraw_rs::architecture::code::repository_named;
use excalidraw_rs::architecture::hand::{self, Gone, Source};
use excalidraw_rs::architecture::{Id, Import, Known, Model, Project, Session, foreign, is_c4, read_import_from};
use excalidraw_rs::folder::{self, OnDisk};
use excalidraw_rs::model::new_id;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub enum Origin {
    Project(PathBuf),
    /// Files that a model was read from.
    Files,
    Server,
}

pub struct Loaded {
    pub project: Project,
    pub origin: Origin,
    /// Where it was read from, if that's here.
    pub path: Option<PathBuf>,
    /// What the model is in, for reports about something that's nowhere else.
    pub name: String,
    /// Where objects are written down, if that's known.
    pub places: BTreeMap<Id, (String, usize)>,
}

/// Names that a model has where nobody says which one it is.
const USUAL: [&str; 6] = ["excalipanel.yaml", "excalipanel.yml", "architecture/excalipanel.yaml", "docs/excalipanel.yaml", "docs/architecture/excalipanel.yaml", "workspace.dsl"];

fn look_around(around: &Around) -> Result<PathBuf> {
    let top = folder::top_of(around.here);
    for dir in [around.here, &top] {
        if let Some(f) = USUAL.iter().map(|u| dir.join(u)).find(|u| u.is_file()) {
            return Ok(f);
        }
        for d in [dir.to_path_buf(), dir.join("architecture"), dir.join("docs"), dir.join("docs/architecture")] {
            let mut all: Vec<PathBuf> = std::fs::read_dir(&d).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "excalipanel") && p.is_file()).collect();
            all.sort();
            match &all[..] {
                [] => {}
                [one] => return Ok(one.clone()),
                l => return Err(wrongly(format!("There are {} projects in {}. Say which one with --model.", l.len(), d.display()))),
            }
        }
    }
    Err(wrongly("There's no model around here. Say where it is with --model, or use --server."))
}

/// A path as people know it, from where they are.
fn shown(around: &Around, p: &Path) -> String {
    let top = folder::top_of(around.here);
    let full = std::fs::canonicalize(p).unwrap_or_else(|_| p.into());
    full.strip_prefix(&top).unwrap_or(&full).to_string_lossy().replace('\\', "/")
}

pub fn load(a: &Ask, around: &Around, key: &str) -> Result<Loaded> {
    if a.server {
        if a.model.is_some() {
            return Err(wrongly("It's either --model or --server."));
        }
        let s = server::Server::from_env(around.env, key)?;
        return Ok(Loaded { project: s.project(a.draft.as_deref())?, origin: Origin::Server, path: None, name: "the landscape".into(), places: BTreeMap::new() });
    }
    let path = match &a.model {
        Some(m) => around.here.join(m),
        None => look_around(around)?,
    };
    let name = shown(around, &path);
    let text = read(&path)?;
    if excalidraw_rs::architecture_ui::is_project(&text) {
        let project = Session::read(&text).map_err(|e| bad_file(format!("{}: {e}", told::line(&name))))?.project().clone();
        return Ok(Loaded { project, origin: Origin::Project(path.clone()), path: Some(path), name, places: BTreeMap::new() });
    }
    let mut p = Project::empty(path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default().as_str(), "Main");
    let i = read_into(&p.model, &p.id, &path, Known::Update, Gone::Keep)?;
    if !i.issues.is_empty() {
        return Err(bad_file(format!("{} can't be read as a model:\n{}", told::line(&name), told::issues(&i.issues, &name))));
    }
    let dir = path.parent().map(|d| shown(around, d)).unwrap_or_default();
    let places = i.places.iter().map(|(id, (f, l))| (id.clone(), (if dir.is_empty() { f.clone() } else { format!("{dir}/{f}") }, *l))).collect();
    let mut s = Session::new(p.clone());
    let commands = i.finished(s.model(), &mut new_id, 0);
    s.run("Read", None, commands).map_err(|e| bad_file(e.message))?;
    p.model = s.model().clone();
    Ok(Loaded { project: p, origin: Origin::Files, path: Some(path), name, places })
}

fn read(p: &Path) -> Result<String> {
    let b = std::fs::read(p).map_err(|e| bad_file(format!("{} can't be read: {e}.", p.display())))?;
    if b.starts_with(b"PK") {
        // looked into later
        return Ok(String::new());
    }
    String::from_utf8(b).map_err(|_| bad_file(format!("{} isn't text.", p.display())))
}

/// The files that a model is in, from the folder of the first on, and which one that is. Another one can only be in there too.
fn files(path: &Path) -> Result<(Box<dyn hand::Shelf>, String)> {
    let b = std::fs::read(path).map_err(|e| bad_file(format!("{} can't be read: {e}.", path.display())))?;
    if b.starts_with(b"PK") {
        let all = foreign::unpacked(&b).map_err(bad_file)?;
        let main = foreign::main_of(&all).ok_or_else(|| bad_file("There's no model in this ZIP."))?;
        return Ok((Box::new(all), main));
    }
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok((Box::new(OnDisk::new(dir)), name))
}

/// What a model in files would do to another one.
pub fn read_into(m: &Model, project: &str, path: &Path, known: Known, gone: Gone) -> Result<Import> {
    let (shelf, main) = files(path)?;
    let i = read_import_from(m, project, &Source { main: &main, shelf: &*shelf }, known, gone, &mut new_id, excalidraw_rs::model::now_ms());
    if gone != Gone::Keep && !i.by_hand && i.issues.is_empty() {
        return Err(wrongly("Only a model that's written by hand can say what's no longer there, so --remove has no place here."));
    }
    Ok(i)
}

/// A model with all files that belong to it, to be sent: the text alone if it's one, and else a ZIP.
pub fn packed(path: &Path) -> Result<Vec<u8>> {
    let b = std::fs::read(path).map_err(|e| bad_file(format!("{} can't be read: {e}.", path.display())))?;
    let text = String::from_utf8_lossy(&b);
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let alone = b.starts_with(b"PK") || is_c4(&text) || !hand::is_by_hand(&text) && foreign::which(&name, &text).is_none() || hand::is_by_hand(&text) && !text.contains("include");
    if alone {
        return Ok(b);
    }
    let (shelf, main) = files(path)?;
    // only what's read, and nothing else that happens to be in the folder
    let seen = Seen { shelf: &*shelf, names: Default::default() };
    let p = Project::empty("", "Main");
    let i = read_import_from(&p.model, "", &Source { main: &main, shelf: &seen }, Known::Update, Gone::Keep, &mut new_id, 0);
    if !i.issues.is_empty() {
        // what it refers to may only be on the server, but what can't be read can't be sent either
        let missing = i.issues.iter().filter(|i| i.message.contains("can't be read") || i.message.contains("isn't a file in this folder")).cloned().collect::<Vec<_>>();
        if !missing.is_empty() {
            return Err(bad_file(told::issues(&missing, &name)));
        }
    }
    let mut all = seen.names.into_inner();
    all.insert(main);
    let all: Vec<(String, Vec<u8>)> = all.into_iter().filter_map(|n| Some((n.clone(), shelf.text(&n).ok()?.into_bytes()))).collect();
    folder::zipped(&all).map_err(bad_file)
}

/// Notes which files are read.
struct Seen<'a> {
    shelf: &'a dyn hand::Shelf,
    names: std::cell::RefCell<std::collections::BTreeSet<String>>,
}

impl hand::Shelf for Seen<'_> {
    fn text(&self, path: &str) -> std::result::Result<String, String> {
        let t = self.shelf.text(path)?;
        self.names.borrow_mut().insert(path.into());
        Ok(t)
    }

    fn names(&self) -> Vec<String> {
        self.shelf.names()
    }
}

/// The repository that's looked at: the one that's said, or the one around here. Which of the model's it is, is told by what's said, by
/// where it comes from, or because there's only one.
pub fn place(a: &Ask, around: &Around, m: &Model) -> Result<Place> {
    let folder = match &a.folder {
        Some(f) => {
            let p = around.here.join(f);
            if !p.is_dir() {
                return Err(bad_file(format!("{} isn't a folder.", told::line(f))));
            }
            p
        }
        None => folder::top_of(around.here),
    };
    let all = &m.landscape.code.repositories;
    let repository = match &a.repository {
        Some(r) => Some(repository_named(m, r).ok_or_else(|| wrongly(format!("The model has no repository “{}”. It has {}.", told::line(r), if all.is_empty() { "none".into() } else { all.values().map(|r| told::line(&r.name)).collect::<Vec<_>>().join(", ") })))?),
        None => folder::origin(&folder).url.and_then(|u| repository_named(m, &u)).or_else(|| all.keys().next().filter(|_| all.len() == 1).cloned()),
    };
    Ok(Place { folder, repository })
}

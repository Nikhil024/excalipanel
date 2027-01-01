//! The names and places of all files in a folder. That's all that's known of them.

use std::collections::BTreeMap;

/// What's right in a folder.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Folder {
    /// The numbers of its files in [`Tree::files`].
    pub files: Vec<usize>,
    /// The names of the folders in it.
    pub folders: Vec<String>,
}

/// Everything in a folder that was looked at, with paths that begin in there and have `/` in them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tree {
    /// In order.
    pub files: Vec<String>,
    folders: BTreeMap<String, Folder>,
    /// Whether there's more than what's looked at.
    pub cut: bool,
    /// Folders that were passed over, as `.gitignore` says so or because what's in them was fetched or built.
    pub passed: Vec<String>,
}

impl Tree {
    pub fn new(mut files: Vec<String>) -> Tree {
        files.sort_unstable();
        files.dedup();
        let mut folders: BTreeMap<String, Folder> = BTreeMap::from([(String::new(), Folder::default())]);
        for (i, f) in files.iter().enumerate() {
            let dir = f.rsplit_once('/').map_or("", |p| p.0);
            if !folders.contains_key(dir) {
                // all that it's in too, from the top on
                for end in dir.match_indices('/').map(|m| m.0).chain([dir.len()]) {
                    let part = &dir[..end];
                    if !folders.contains_key(part) {
                        folders.insert(part.into(), Folder::default());
                        let (up, name) = part.rsplit_once('/').unwrap_or(("", part));
                        if let Some(u) = folders.get_mut(up) {
                            u.folders.push(name.into());
                        }
                    }
                }
            }
            if let Some(d) = folders.get_mut(dir) {
                d.files.push(i);
            }
        }
        Tree { files, folders, cut: false, passed: vec![] }
    }

    pub fn is_file(&self, path: &str) -> bool {
        self.files.binary_search_by(|f| f.as_str().cmp(path)).is_ok()
    }

    pub fn is_folder(&self, path: &str) -> bool {
        self.folders.contains_key(path)
    }

    /// Whether there's a file or a folder. A folder that was passed over is there as well.
    pub fn has(&self, path: &str) -> bool {
        self.is_folder(path) || self.is_file(path) || self.passed.iter().any(|p| path == p || path.starts_with(p.as_str()) && path[p.len()..].starts_with('/'))
    }

    pub fn folder(&self, path: &str) -> Option<&Folder> {
        self.folders.get(path)
    }

    /// The same path, for as long as this is there.
    pub fn own(&self, path: &str) -> Option<&str> {
        self.folders.get_key_value(path).map(|f| f.0.as_str())
    }

    pub fn folders(&self) -> impl Iterator<Item = (&String, &Folder)> {
        self.folders.iter()
    }

    /// The names of the files right in a folder.
    pub fn names(&self, folder: &str) -> impl Iterator<Item = &str> {
        self.folders.get(folder).into_iter().flat_map(|f| &f.files).map(|i| self.files[*i].rsplit('/').next().unwrap_or_default())
    }

    /// All files in a folder, however deep.
    pub fn within(&self, folder: &str) -> &[String] {
        if folder.is_empty() {
            return &self.files;
        }
        let start = format!("{folder}/");
        let from = self.files.partition_point(|f| f.as_str() < start.as_str());
        let n = self.files[from..].partition_point(|f| f.starts_with(&start));
        &self.files[from..from + n]
    }
}

pub(super) fn joined(a: &str, b: &str) -> String {
    if a.is_empty() { b.into() } else { format!("{a}/{b}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_folders_are_there_with_what_is_in_them() {
        let t = Tree::new(["b/x/1.rs", "a.txt", "b/2.rs", "b-c/3.rs", "b/x/y/z/4.rs"].map(Into::into).to_vec());
        let mut top = t.folder("").unwrap().folders.clone();
        top.sort();
        assert_eq!(top, ["b", "b-c"]);
        assert_eq!(t.within("b"), ["b/2.rs", "b/x/1.rs", "b/x/y/z/4.rs"]);
        assert_eq!(t.within("b/x/y"), ["b/x/y/z/4.rs"]);
        assert!(t.has("b/x/y") && t.has("b/2.rs") && !t.has("b/2") && !t.has("c"));
        assert_eq!(t.names("b").collect::<Vec<_>>(), ["2.rs"]);
    }
}

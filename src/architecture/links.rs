//! Where the links of a project lead. Only web pages, mail addresses and files on this computer are ever opened, and
//! what's shared with others doesn't have the paths of files.

use super::{Link, Model, markdown};
use crate::app::{is_web, web_address};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// With its scheme.
    Web(String),
    /// With `mailto:`.
    Mail(String),
    /// A path on this computer, as it's written.
    File(String),
    /// Something that's never opened.
    Refused,
}

/// Endings of texts that would else be taken for a web address.
const TEXTS: [&str; 24] = [
    "md", "txt", "pdf", "rs", "py", "js", "ts", "go", "java", "rb", "sh", "sql", "json", "yaml", "yml", "toml", "xml", "html", "csv", "doc", "docx", "png",
    "svg", "log",
];

/// Endings of what does something when it's opened.
const PROGRAMS: [&str; 48] = [
    "exe", "com", "bat", "cmd", "msi", "msp", "msix", "appx", "scr", "pif", "cpl", "ps1", "psm1", "psd1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta",
    "jar", "lnk", "url", "reg", "inf", "gadget", "application", "msc", "sh", "bash", "zsh", "fish", "csh", "run", "bin", "command", "tool", "workflow",
    "desktop", "appimage", "deb", "rpm", "dmg", "pkg", "app", "chm", "scf",
];

fn unescaped(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(s.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Tells what a link leads to by how it's written. Nothing is looked up.
pub fn target(link: &str) -> Target {
    let s = link.trim();
    if s.is_empty() || s.chars().any(char::is_control) {
        return Target::Refused;
    }
    let web = |s: &str| web_address(s).map_or(Target::Refused, Target::Web);
    let bytes = s.as_bytes();
    // a drive of Windows, which looks like a scheme
    if bytes.len() > 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/') {
        return Target::File(s.into());
    }
    // other computers are asked for a password as soon as they're looked at
    if s.starts_with("\\\\") || s.starts_with("//") {
        return Target::Refused;
    }
    if ["/", "./", "../", "~/", ".\\", "..\\"].iter().any(|p| s.starts_with(p)) {
        return Target::File(s.into());
    }
    if let Some((scheme, rest)) = s.split_once(':').filter(|(a, _)| !a.is_empty() && !a.contains(['/', '\\', '?', '#', '@', ' '])) {
        return match scheme.to_ascii_lowercase().as_str() {
            a @ ("http" | "https") if rest.starts_with("//") => web(&format!("{a}:{rest}")),
            "mailto" if rest.contains('@') && !rest.contains(|c: char| c.is_whitespace() || c == '"') => Target::Mail(format!("mailto:{rest}")),
            "file" => match rest.strip_prefix("//").unwrap_or(rest) {
                p if p.starts_with('/') && !p.starts_with("//") => {
                    // as in file:///C:/notes.txt
                    let p = if p.len() > 2 && p.as_bytes()[2] == b':' { &p[1..] } else { p };
                    unescaped(p).filter(|p| !p.chars().any(char::is_control)).map_or(Target::Refused, Target::File)
                }
                _ => Target::Refused,
            },
            // a port
            a if (a.contains('.') || a == "localhost") && rest.starts_with(|c: char| c.is_ascii_digit()) => web(s),
            _ => Target::Refused,
        };
    }
    if s.contains('@') && !s.contains(['/', '\\', ' ']) {
        return Target::Mail(format!("mailto:{s}"));
    }
    let ending = |list: &[&str]| s.rsplit_once('.').is_some_and(|(_, e)| list.contains(&e.to_ascii_lowercase().as_str()));
    if !s.contains('/') && ending(&TEXTS) {
        return Target::File(s.into());
    }
    match web_address(s) {
        Some(w) if is_web(&w) => Target::Web(w),
        _ if s.contains(['/', '\\']) => Target::File(s.into()),
        _ => Target::Refused,
    }
}

pub fn is_local(link: &str) -> bool {
    matches!(target(link), Target::File(_))
}

/// The full path of a file. Those that aren't full are looked for next to the project's file.
pub fn full_path(path: &str, project: Option<&Path>) -> Option<PathBuf> {
    if let Some(rest) = path.strip_prefix("~/") {
        let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })?;
        return Some(Path::new(&home).join(rest));
    }
    let p = Path::new(path);
    if p.is_absolute() { Some(p.into()) } else { Some(project?.parent()?.join(p)) }
}

/// Whether a file does something when it's opened, going by its name.
pub fn is_program(path: &Path) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
    // Windows leaves out what's at the end, and has more behind a colon
    let name = name.trim_end_matches(['.', ' ']);
    name.contains(':') || name.rsplit_once('.').is_some_and(|(_, e)| PROGRAMS.contains(&e))
}

/// The links that others can use too.
pub fn shareable(links: &[Link]) -> Vec<Link> {
    links.iter().filter(|l| !is_local(&l.url)).cloned().collect()
}

/// A model as it can be given to others: no path of a file on this computer is in its links, nor in those of its texts.
pub fn for_sharing(m: &Model) -> Model {
    let mut m = m.clone();
    for o in m.objects.values_mut().filter(|o| !o.links.is_empty() || !o.description.is_empty()) {
        let o = Arc::make_mut(o);
        (o.links, o.description) = (shareable(&o.links), markdown::without_local_links(&o.description));
    }
    for c in m.connections.values_mut().filter(|c| !c.links.is_empty() || !c.description.is_empty()) {
        let c = Arc::make_mut(c);
        (c.links, c.description) = (shareable(&c.links), markdown::without_local_links(&c.description));
    }
    for d in m.diagrams.values_mut().filter(|d| !d.description.is_empty()) {
        let d = Arc::make_mut(d);
        d.description = markdown::without_local_links(&d.description);
    }
    for d in m.decisions.values_mut() {
        let d = Arc::make_mut(d);
        d.links = shareable(&d.links);
        for t in [&mut d.context, &mut d.decision, &mut d.notes] {
            *t = markdown::without_local_links(t);
        }
    }
    for c in m.contracts.values_mut() {
        let c = Arc::make_mut(c);
        c.description = markdown::without_local_links(&c.description);
        c.file.clear();
        if is_local(&c.url) {
            c.url.clear();
        }
        c.servers.retain(|s| !is_local(&s.url));
    }
    for c in m.channels.values_mut().filter(|c| !c.description.is_empty()) {
        let c = Arc::make_mut(c);
        c.description = markdown::without_local_links(&c.description);
    }
    for d in m.documents.values_mut().filter(|d| !d.text.is_empty()) {
        let d = Arc::make_mut(d);
        d.text = markdown::without_local_links(&d.text);
    }
    m
}

//! Documents with what's attached to them, and pages of Markdown that others wrote, as they're read from a folder.

use super::contracts::node;
use super::{Command, Decision, DecisionStatus, Document, Id, MOST_ATTACHED, MOST_ATTACHED_IN_ALL, MOST_IN_DOCUMENT, Model, Record, Transition, links, markdown, mentions, plain_name};
use crate::model::FileData;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// How many files are read of a folder, how deep, and how many entries are looked at.
pub const MOST_PAGES: usize = 500;
pub const MOST_DEEP: usize = 8;
pub const MOST_ENTRIES: usize = 20_000;

/// Types of pictures that are shown in a text, by what they begin with.
const PICTURES: [(&[u8], &str); 6] = [
    (b"\x89PNG\r\n\x1a\n", "image/png"), (b"\xff\xd8\xff", "image/jpeg"), (b"GIF87a", "image/gif"), (b"GIF89a", "image/gif"), (b"BM", "image/bmp"), (b"RIFF", "image/webp"),
];

/// What a file is, going by what's in it, and only by its name for what does no harm. Anything else is only bytes.
pub fn type_of(name: &str, bytes: &[u8]) -> &'static str {
    let picture = PICTURES.iter().find(|p| bytes.starts_with(p.0)).map(|p| p.1);
    // two letters can be the beginning of any text, so what follows them has to be right as well: how long the next part is, and three zeros
    let is_one = |p: &str| match p {
        "image/webp" => bytes.get(8..12) == Some(b"WEBP"),
        "image/bmp" => matches!(bytes.get(14..18), Some([12 | 16 | 40 | 52 | 56 | 64 | 108 | 124, 0, 0, 0])),
        _ => true,
    };
    if let Some(p) = picture.filter(|p| is_one(p)) {
        return p;
    }
    if bytes.starts_with(b"%PDF-") {
        return "application/pdf";
    }
    match name.rsplit_once('.').map(|e| e.1.to_lowercase()).as_deref() {
        Some("svg") if bytes.len() < 4 << 20 && std::str::from_utf8(bytes).is_ok_and(|s| s.contains("<svg")) => "image/svg+xml",
        Some("txt" | "md" | "csv" | "log" | "json" | "yaml" | "yml") if std::str::from_utf8(bytes).is_ok() => "text/plain",
        _ => "application/octet-stream",
    }
}

/// Whether something is shown as a picture where it's named in a text.
pub fn is_picture(mime: &str) -> bool {
    mime.starts_with("image/")
}

/// The name of a file without a way to it, or anything that can't be in one.
pub fn file_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let plain: String = last.chars().map(|c| if c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}') { '_' } else { c }).collect();
    let plain = plain.trim().trim_start_matches('.').trim_end_matches(['.', ' ']);
    if plain.is_empty() {
        return "file".into();
    }
    // the ending says what it is, so it's the rest that's cut
    let (n, most) = (plain.chars().count(), 120);
    if n <= most {
        return plain.into();
    }
    let ending = plain.rsplit_once('.').map(|e| e.1).filter(|e| e.chars().count() <= 10).map(|e| format!(".{e}")).unwrap_or_default();
    plain.chars().take(most - ending.chars().count()).collect::<String>() + &ending
}

pub fn size_text(bytes: u64) -> String {
    match bytes {
        0..1_024 => format!("{bytes} B"),
        1_024..1_048_576 => format!("{} kB", bytes.div_ceil(1_024)),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

impl super::Project {
    /// What an attached file is called, in any of the models that there are.
    pub fn attached_name(&self, id: &str) -> Option<String> {
        let models = std::iter::once(&self.model).chain(self.drafts.iter().map(|d| &d.model)).chain(self.versions.iter().map(|v| &*v.model));
        models.flat_map(|m| m.documents.values()).find_map(|d| d.attachments.get(id)).map(|a| a.name.clone())
    }
}

/// How much is attached to all documents.
pub fn attached(m: &Model) -> u64 {
    m.documents.values().flat_map(|d| d.attachments.values()).map(|a| a.size).fold(0, u64::saturating_add)
}

/// Why something can't be attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooMuch {
    Empty,
    One,
    InAll,
}

/// Whether there's room for one more file.
pub fn room_for(m: &Model, size: u64) -> Result<(), TooMuch> {
    match () {
        _ if size == 0 => Err(TooMuch::Empty),
        _ if size > MOST_ATTACHED => Err(TooMuch::One),
        _ if attached(m).saturating_add(size) > MOST_ATTACHED_IN_ALL => Err(TooMuch::InAll),
        _ => Ok(()),
    }
}

// ----------------------------------------------------------------- reading a folder

/// What a page of a folder is taken for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum As {
    Document,
    Decision,
}

/// A page as it was found, before anything is done with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// From the folder that was chosen.
    pub path: String,
    pub title: String,
    pub kind: As,
    /// Whether there's something of that kind and that title already.
    pub known: bool,
    pub text: String,
    /// Words that it's marked with. They're only used if there are tags of these names.
    pub tags: Vec<String>,
    pub decision: Decision,
}

/// What's between two lines of dashes at the beginning, and the rest.
fn front(text: &str) -> (Option<&str>, &str) {
    let t = text.trim_start_matches('\u{feff}');
    let Some(rest) = t.strip_prefix("---\n").or(t.strip_prefix("---\r\n")) else { return (None, t) };
    let mut at = 0;
    for l in rest.split_inclusive('\n').take(200) {
        if matches!(l.trim_end(), "---" | "...") {
            return (Some(&rest[..at]), &rest[at + l.len()..]);
        }
        at += l.len();
    }
    (None, t)
}

/// The parts of a text below headings of the second level, by what those say in small letters.
fn chapters(text: &str) -> (String, Vec<(String, String)>) {
    let mut out: Vec<(String, String)> = vec![];
    let mut before = String::new();
    let mut fence: Option<String> = None;
    for l in text.lines() {
        let t = l.trim_start();
        let mark: String = t.chars().take_while(|c| matches!(c, '`' | '~')).collect();
        if mark.len() >= 3 {
            fence = match fence.take() {
                Some(f) if mark.starts_with(&f) => None,
                Some(f) => Some(f),
                None => Some(mark),
            };
        }
        let head = l.strip_prefix("## ").filter(|_| fence.is_none());
        match head {
            Some(h) => out.push((h.trim().trim_end_matches('#').trim().to_lowercase(), String::new())),
            None => {
                let to = out.last_mut().map_or(&mut before, |c| &mut c.1);
                to.push_str(l);
                to.push('\n');
            }
        }
    }
    (before, out)
}

fn status_of(s: &str) -> Option<DecisionStatus> {
    let s = s.to_lowercase();
    let first = s.split(|c: char| !c.is_alphabetic()).find(|w| !w.is_empty())?;
    Some(match first {
        "proposed" | "draft" | "pending" | "open" => DecisionStatus::Draft,
        "accepted" | "approved" | "decided" | "done" => DecisionStatus::Accepted,
        "rejected" | "declined" => DecisionStatus::Rejected,
        "superseded" | "replaced" => DecisionStatus::Superseded,
        "deprecated" | "obsolete" => DecisionStatus::Deprecated,
        _ => return None,
    })
}

fn day_of(s: &str) -> Option<String> {
    let d = s.trim().get(..10)?;
    chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok().map(|d| d.format("%Y-%m-%d").to_string())
}

/// A part of a decision that says something about it, and not what it is.
fn is_beside_it(head: &str) -> bool {
    head.strip_prefix("decision").is_some_and(|r| ["driver", "maker", "date", "status"].iter().any(|w| r.trim_start_matches([' ', '-']).starts_with(w)))
}

/// Reads one page. A page is a decision if it's in a folder for these, or has what one has: a status, and what was decided.
pub fn page(m: &Model, path: &str, text: &str) -> Page {
    let text = text.replace("\r\n", "\n");
    let (head, body) = front(&text);
    // nothing of it is needed, so what can't be read is passed over
    let said = head.and_then(|h| node::read(h).ok()).unwrap_or_default();
    let word = |keys: &[&str]| keys.iter().map(|k| said.get(k).text().trim().to_string()).find(|s| !s.is_empty()).unwrap_or_default();
    let file = path.rsplit('/').next().unwrap_or(path);
    let stem = file.rsplit_once('.').map_or(file, |s| s.0);
    let mut lines = body.lines().skip_while(|l| l.trim().is_empty());
    let first = lines.next().and_then(|l| l.strip_prefix("# ")).map(|t| t.trim().trim_end_matches('#').trim().to_string());
    // the first heading is the title, so it isn't in the text as well, unless another one is said at the top
    let above = plain_name(&word(&["title"]));
    let is_title = first.as_ref().map(|f| plain_name(&markdown::plain(f))).is_some_and(|f| above.is_empty() || above.ends_with(&f) || f.ends_with(&above));
    let rest = if is_title { lines.collect::<Vec<_>>().join("\n") } else { body.to_string() };
    let title = [word(&["title"]), first.map(|t| markdown::plain(&t)).unwrap_or_default(), stem.replace(['-', '_'], " ")].into_iter().find(|t| !t.trim().is_empty()).unwrap_or_else(|| "Untitled".into());
    let digits = |s: &str| s.chars().take_while(char::is_ascii_digit).collect::<String>();
    // such as `12. Use Kafka`, or a file with a number at the beginning
    let numbered = Some(digits(&title)).filter(|d| !d.is_empty() && title[d.len()..].starts_with(['.', ':', ')'])).or_else(|| title.to_lowercase().strip_prefix("adr").map(|r| digits(r.trim_start_matches([' ', '-', '#', '0']))).filter(|d| !d.is_empty()));
    let number = numbered.clone().or_else(|| Some(digits(stem)).filter(|d| (2..=5).contains(&d.len()))).and_then(|d| d.parse::<u32>().ok()).unwrap_or(0);
    let folder = path.to_lowercase();
    let within = folder.rsplit_once('/').is_some_and(|(d, _)| d.split('/').any(|p| matches!(p, "adr" | "adrs" | "decisions" | "decision-records" | "architecture-decisions")));
    let (before, parts) = chapters(&rest);
    // the first name counts most, and what's called exactly that comes before what only begins like it
    let find = |names: &[&str]| names.iter().find_map(|n| parts.iter().position(|p| p.0 == *n).or_else(|| parts.iter().position(|p| p.0.starts_with(n) && !is_beside_it(&p.0))));
    let at = |i: Option<usize>| i.map(|i| parts[i].1.trim().to_string()).unwrap_or_default();
    let part = |names: &[&str]| at(find(names));
    let is_status = |l: &str| Some(l.trim_start_matches(['*', '-', ' ', '_']).strip_prefix("Status")?.trim_start_matches(['*', ':', ' ', '_']).to_string());
    let is_date = |l: &str| day_of(l.trim_start_matches(['*', '-', ' ', '_']).strip_prefix("Date")?.trim_start_matches(['*', ':', ' ', '_']));
    let status = [word(&["status"]), part(&["status"])].iter().find_map(|s| status_of(s)).or_else(|| {
        before.lines().find_map(|l| status_of(&is_status(l)?))
    });
    let what = part(&["decision outcome", "decision"]);
    let is_decision = !what.is_empty() && status.is_some() || within && (number > 0 && !what.is_empty() || status.is_some());
    let title = match &numbered {
        Some(_) if is_decision => {
            let t = title.trim_start_matches(|c: char| c.is_ascii_alphabetic() && title.to_lowercase().starts_with("adr"));
            t.trim_start_matches(|c: char| c.is_ascii_digit() || matches!(c, '.' | ':' | ')' | ' ' | '-' | '#')).to_string()
        }
        _ => title,
    };
    let title = if title.trim().is_empty() { stem.to_string() } else { title.trim().chars().take(300).collect() };
    let tags = match said.get("tags") {
        node::Node::List(l) => l.iter().take(50).map(|t| t.text().to_string()).collect(),
        n => n.text().split(',').take(50).map(|t| t.trim().to_string()).collect::<Vec<_>>(),
    };
    let kind = if is_decision { As::Decision } else { As::Document };
    let mut d = Decision::default();
    if is_decision {
        let date = [word(&["date"]), part(&["date"])].iter().find_map(|s| day_of(s)).or_else(|| before.lines().find_map(is_date));
        let context = find(&["context", "problem"]).filter(|i| !parts[*i].1.trim().is_empty());
        // what's between the title and the first part says other things as well, such as who decided
        let above = before.lines().filter(|l| is_status(l).is_none_or(|s| status_of(&s).is_none()) && is_date(l).is_none()).collect::<Vec<_>>().join("\n").trim().to_string();
        let (context, above) = if context.is_some() { (at(context), above) } else { (before.trim().to_string(), String::new()) };
        let gone = [find(&["context", "problem"]), find(&["decision outcome", "decision"])];
        // all else stays as it was, one after the other. What was read of a part needn't be said again
        let notes = parts.iter().enumerate().filter(|(i, _)| !gone.contains(&Some(*i))).filter_map(|(i, (h, t))| {
            let is_read = |l: &str| match Some(i) {
                i if i == find(&["status"]) => l.trim().trim_matches(['*', '_', '.', '`']).chars().all(char::is_alphabetic) && status_of(l).is_some(),
                i if i == find(&["date"]) => l.trim().len() == 10 && day_of(l).is_some(),
                _ => false,
            };
            let t = t.trim();
            let (first, rest) = t.split_once('\n').unwrap_or((t, ""));
            let t = if is_read(first) { rest.trim() } else { t };
            let mut h = h.chars();
            let head = h.next().map(|c| c.to_uppercase().chain(h).collect::<String>()).unwrap_or_default();
            (!t.is_empty()).then(|| format!("## {head}\n\n{t}"))
        });
        let notes = Some(above).filter(|a| !a.is_empty()).into_iter().chain(notes).collect::<Vec<_>>().join("\n\n");
        d = Decision { number, title: title.clone(), status: status.unwrap_or_default(), context, decision: what, notes, date, ..Default::default() };
    }
    let same = plain_name(&title);
    let known = match kind {
        As::Document => m.documents.values().any(|d| plain_name(&d.title) == same),
        As::Decision => m.decisions.values().any(|d| plain_name(&d.title) == same),
    };
    Page { path: path.into(), title, kind, known, text: rest.trim().to_string(), tags: tags.into_iter().filter(|t| !t.is_empty()).collect(), decision: d }
}

/// A path within the folder that a link in one of its files leads to. Nothing if it leads out of it, or elsewhere.
pub fn beside(path: &str, link: &str) -> Option<String> {
    let link = link.split(['#', '?']).next()?;
    if link.is_empty() || link.contains(':') || link.starts_with(['/', '\\', '~']) || link.contains('\\') {
        return None;
    }
    let mut at: Vec<String> = path.split('/').map(String::from).collect();
    at.pop();
    for p in link.split('/') {
        match node::unescaped(p).as_str() {
            "" | "." => {}
            ".." => drop(at.pop()?),
            p if p.contains(['/', '\\', '\0']) => return None,
            p => at.push(p.into()),
        }
    }
    (!at.is_empty()).then(|| at.join("/"))
}

/// The pictures of the folder that a page shows, by their paths.
pub fn pictures_of(p: &Page) -> Vec<String> {
    let mut out = vec![];
    markdown::with_links_outside_code(&p.text, &mut |_, a| {
        let ending = a.rsplit_once('.').map(|e| e.1.to_lowercase()).unwrap_or_default();
        if matches!(ending.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg") && let Some(b) = beside(&p.path, a) && !out.contains(&b) {
            out.push(b);
        }
        None
    });
    out
}

/// What taking pages over comes to.
#[derive(Clone, Debug, Default)]
pub struct Taken {
    pub commands: Vec<Command>,
    /// What's attached to them, to be added to the project first.
    pub files: Vec<Arc<FileData>>,
    /// Links to files of the folder that aren't taken over, which stay as texts.
    pub loose: usize,
    /// Pictures that there's no room for.
    pub left: usize,
}

/// Makes records of pages. Links between them become names that follow, and pictures are attached. `pictures` has those that could be
/// read. `author` is only for decisions that don't say who made them.
pub fn taken(m: &Model, pages: &[&Page], pictures: &BTreeMap<String, Vec<u8>>, author: &str, time: i64, new_id: &mut dyn FnMut() -> Id) -> Taken {
    let mut out = Taken::default();
    let ids: HashMap<&str, (As, Id)> = pages.iter().map(|p| (p.path.as_str(), (p.kind, new_id()))).collect();
    let mut room = MOST_ATTACHED_IN_ALL.saturating_sub(attached(m));
    let mut number = m.decisions.values().map(|d| d.number).max().unwrap_or(0);
    let mut used: std::collections::BTreeSet<u32> = m.decisions.values().map(|d| d.number).collect();
    for p in pages {
        let mut own: BTreeMap<String, Id> = BTreeMap::new();
        let mut attachments = BTreeMap::new();
        let (mut loose, mut left) = (0, 0);
        let mut changed = |text: &str, files: &mut Vec<Arc<FileData>>, new_id: &mut dyn FnMut() -> Id| {
            markdown::with_links_outside_code(text, &mut |label, a| {
                let Some(to) = beside(&p.path, a) else {
                    // a path of whoever wrote it means nothing here
                    return links::is_local(a).then(|| { loose += 1; label.to_string() });
                };
                if let Some((kind, id)) = ids.get(to.as_str()) {
                    let kind = if *kind == As::Decision { super::Kind::Decision } else { super::Kind::Document };
                    return Some(format!("[{label}]({})", mentions::address(kind, id)));
                }
                // only documents have files
                if let Some(bytes) = pictures.get(&to).filter(|_| p.kind == As::Document) {
                    if let Some(id) = own.get(&to) {
                        return Some(format!("[{label}]({}{id})", mentions::ATTACHED));
                    }
                    let size = bytes.len() as u64;
                    if size == 0 || size > MOST_ATTACHED || size > room {
                        left += 1;
                        return Some(label.to_string());
                    }
                    room -= size;
                    let name = file_name(&to);
                    let mut f = FileData::from_bytes(type_of(&name, bytes), bytes);
                    f.id = new_id();
                    let id = f.id.clone();
                    attachments.insert(id.clone(), super::Attachment { name, size, extra: Default::default() });
                    own.insert(to, id.clone());
                    files.push(Arc::new(f));
                    return Some(format!("[{label}]({}{id})", mentions::ATTACHED));
                }
                loose += 1;
                Some(label.to_string())
            })
        };
        let id = ids[p.path.as_str()].1.clone();
        let record = match p.kind {
            As::Document => {
                let mut text = changed(&p.text, &mut out.files, new_id);
                if text.len() > MOST_IN_DOCUMENT {
                    let end = (0..=MOST_IN_DOCUMENT).rev().find(|i| text.is_char_boundary(*i)).unwrap_or(0);
                    text.truncate(end);
                }
                let tags = m.tags.values().filter(|t| p.tags.iter().any(|x| plain_name(x) == plain_name(&t.name))).map(|t| t.id.clone()).collect();
                Record::Document(Arc::new(Document { id, title: p.title.clone(), text, tags, attachments, ..Default::default() }))
            }
            As::Decision => {
                let mut d = p.decision.clone();
                for t in [&mut d.context, &mut d.decision, &mut d.notes] {
                    *t = changed(t, &mut out.files, new_id);
                }
                // its own number, if that isn't another's
                if d.number == 0 || !used.insert(d.number) {
                    number = used.last().copied().unwrap_or(0).max(number).saturating_add(1);
                    used.insert(number);
                    d.number = number;
                }
                if d.author.is_empty() {
                    d.author = author.into();
                }
                d.transitions = vec![Transition { status: d.status, author: author.into(), time, extra: Default::default() }];
                Record::Decision(Arc::new(Decision { id, ..d }))
            }
        };
        out.loose += loose;
        out.left += left;
        out.commands.push(Command::Put { record });
    }
    out
}

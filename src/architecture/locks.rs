//! Objects that only their teams change. A server knows who's in a team and says no; the app asks the same here, so that nobody
//! has to find out from the server. For a file it means nothing.

use super::{ChangeSet, Code, Diagram, Error, Id, Model, Object, ObjectKind, Record};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Whether an object is for its teams only. Without any, a lock has nobody it's for, so it's none.
pub fn is_locked(o: &Object) -> bool {
    o.locked && !o.teams.is_empty()
}

fn owns(o: &Object, teams: &BTreeSet<Id>) -> bool {
    !is_locked(o) || o.teams.iter().any(|t| teams.contains(t))
}

/// Fields that change along with others, and don't count as changing something.
fn differs(a: &Record, b: &Record) -> bool {
    let bare = |r: &Record| match r.clone() {
        // an instance gets another name along with what it's of, which nobody has to be asked about
        Record::Object(o) if o.kind == ObjectKind::Instance => Record::Object(Object { updated: 0, name: String::new(), ..(*o).clone() }.into()),
        Record::Object(o) => Record::Object(Object { updated: 0, ..(*o).clone() }.into()),
        Record::Connection(mut c) => {
            Arc::make_mut(&mut c).updated = 0;
            Record::Connection(c)
        }
        Record::Diagram(mut d) => {
            let x = Arc::make_mut(&mut d);
            (x.updated, x.camera) = (0, None);
            Record::Diagram(d)
        }
        Record::Flow(mut f) => {
            Arc::make_mut(&mut f).updated = 0;
            Record::Flow(f)
        }
        r => r,
    };
    bare(a) != bare(b)
}

/// Whether a diagram is another one only in where its frames are. These follow from what's in them and from the names of nodes, so whoever
/// renames a node has nothing to do with the diagram. One with nothing in it only has the size that somebody gave it.
fn only_refits(after: &Model, a: &Diagram, b: &Diagram) -> bool {
    let frames = super::fitted(after, b);
    let bare = |d: &Diagram| {
        let mut d = Diagram { updated: 0, camera: None, ..d.clone() };
        for p in d.placements.values_mut().filter(|p| frames.contains_key(&p.id)) {
            (p.x, p.y, p.width, p.height) = (0.0, 0.0, 0.0, 0.0);
        }
        d
    };
    bare(a) == bare(b)
}

/// Says no if a change of how things are now touches something that's locked for others. It looks at what came of a request
/// and not at what was asked, so it's the same for many at once, for merging and for importing. `teams` are those that
/// whoever asks is in. Admins don't have to be asked about.
pub fn locks(before: &Model, after: &Model, set: &ChangeSet, teams: &BTreeSet<Id>) -> Result<(), Error> {
    let no = |o: &Object, what: &str| Error {
        code: Code::ReadOnly,
        message: format!("“{}” is locked by its owners, so {what}.", o.name),
        id: o.id.clone(),
        field: "locked".into(),
    };
    // whoever changes something has to be allowed by how it was, and by how it is after that
    let locked = |id: &str| [before, after].into_iter().filter_map(|m| m.objects.get(id)).find(|o| !owns(o, teams));
    for c in &set.changes {
        if let (Some(a), Some(b)) = (&c.before, &c.after)
            && !differs(a, b)
        {
            continue;
        }
        for r in [&c.before, &c.after].into_iter().flatten() {
            match r {
                Record::Diagram(_) if matches!((&c.before, &c.after), (Some(Record::Diagram(a)), Some(Record::Diagram(b))) if only_refits(after, a, b)) => {}
                Record::Object(_) => {
                    if let Some(o) = locked(&c.id) {
                        return Err(no(o, "only they can change it"));
                    }
                }
                Record::Connection(k) => {
                    if let Some(o) = locked(&k.from) {
                        return Err(no(o, "only they can change what goes out of it"));
                    }
                }
                Record::Diagram(d) => {
                    if let Some(o) = locked(&d.scope) {
                        return Err(no(o, "only they can change its diagrams"));
                    }
                }
                Record::DiagramGroup(g) => {
                    if let Some(o) = locked(&g.scope) {
                        return Err(no(o, "only they can change its diagrams"));
                    }
                }
                Record::Flow(f) => {
                    let scope = [before, after].into_iter().find_map(|m| m.diagrams.get(&f.diagram)).map(|d| d.scope.clone());
                    if let Some(o) = scope.and_then(|s| locked(&s)) {
                        return Err(no(o, "only they can change its flows"));
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

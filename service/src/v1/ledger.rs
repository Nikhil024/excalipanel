//! What there is for each operation of the API that this one was compared with, or why there's nothing. The names are the only thing
//! that's taken from there: neither addresses nor contents are meant to be the same.

use super::ALL;

/// The operations that were looked at, one in each line.
const LOOKED_AT: &str = include_str!("reference.txt");

/// What there's no equivalent of, and why.
pub const GAPS: &[(&str, &str)] = &[
    ("organizations/create", "A key belongs to one organization and has nothing to do with others. People make them on the page of the server."),
    ("organizations/delete", "All that's in it would be gone, with the key itself. Only a person does that, on the page of the organization."),
    ("versions/reverts/update", "The history is only ever added to, so what was said about going back stays. The version that was kept right before it can be described with versions.update"),
];

/// For each of them, the operations that do the same, or why there's none. Those that are neither come with nothing.
pub fn ledger() -> Vec<(&'static str, Vec<String>, Option<&'static str>)> {
    LOOKED_AT.lines().filter(|l| !l.is_empty()).map(|name| {
        let ours = ALL.iter().filter(|o| o.like.contains(&name)).map(|o| format!("{} /api/v1{}", o.method, o.path)).collect();
        (name, ours, GAPS.iter().find(|g| g.0 == name).map(|g| g.1))
    }).collect()
}

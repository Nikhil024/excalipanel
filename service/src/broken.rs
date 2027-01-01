//! Rules that are broken since the last look, for webhooks that are to be told. A landscape is only looked at if one of these wants to know, and once it was
//! changed. What was broken already when somebody began to ask is no news.

use crate::error::Result;
use crate::hooks::{Tale, tell_all};
use crate::sql::{OptionalExtension, params};
use crate::{Service, print_of};
use excalidraw_rs::architecture::rules::{Breach, check_model};
use excalidraw_rs::architecture::{Id, Kind};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

pub const TABLES: &str = "
CREATE TABLE rules_looked (landscape TEXT PRIMARY KEY REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL) STRICT;
CREATE TABLE rules_broken (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, print TEXT NOT NULL, name TEXT NOT NULL, record TEXT NOT NULL, PRIMARY KEY (landscape, print)
) STRICT;
";

/// How many are remembered of a landscape.
const MOST: usize = 2000;
/// More than this at once is one change of a rule, and each by itself would only be noise.
const AT_ONCE: usize = 50;

impl Service {
    /// Looks at the landscapes that were changed since. Gives how many were.
    pub fn look_at_rules(&self) -> Result<usize> {
        let all: Vec<(Id, Option<i64>)> = {
            let db = self.store.db();
            // somebody has to want it: the family, or one of its two events
            const WANTED: &str = "FROM hooks h JOIN landscapes l ON l.organization = h.organization WHERE h.active <> 0 AND l.deleted IS NULL AND h.events LIKE '%violation%'
                AND (h.everywhere <> 0 OR EXISTS (SELECT 1 FROM hook_landscapes x WHERE x.hook = h.id AND x.landscape = l.id AND x.chosen <> 0))";
            // whoever asks for it again some day begins anew
            db.execute(&format!("DELETE FROM rules_looked WHERE landscape NOT IN (SELECT l.id {WANTED})"), [])?;
            let q = format!("SELECT l.id, r.seq FROM landscapes l LEFT JOIN rules_looked r ON r.landscape = l.id WHERE (r.seq IS NULL OR r.seq <> l.seq) AND l.id IN (SELECT l.id {WANTED}) ORDER BY l.id LIMIT 200");
            db.prepare_cached(&q)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?
        };
        let n = all.len();
        for (landscape, before) in all {
            if let Err(e) = self.look_at_rules_of(&landscape, before) {
                eprintln!("rules of {landscape}: {e}");
            }
        }
        Ok(n)
    }

    fn look_at_rules_of(&self, landscape: &str, before: Option<i64>) -> Result<()> {
        let shared = crate::library::verdicts(&self.store.db(), landscape)?;
        // nobody has to wait for it
        let (seq, m) = self.hub.look(landscape, |l| (l.at() as i64, l.project().model.clone()))?;
        let o = check_model(&m, &excalidraw_rs::architecture::Graph::new(&m), &shared);
        let print = |b: &Breach| print_of(&format!("{}/{}", b.rule, b.key))[..32].to_string();
        // what isn't among the first of too many could be broken still
        let all_told = !o.cut && o.open().nth(MOST).is_none();
        let left: HashSet<String> = o.breaches.iter().filter(|b| b.except.is_some()).map(print).collect();
        let now: BTreeMap<String, (String, Map<String, Value>)> = {
            let all = o.open().take(MOST).map(|b| {
                let rule = m.landscape.rules.get(&b.rule);
                let name = rule.map(|r| r.name.clone()).unwrap_or_default();
                let objects: Vec<Value> = b.objects.iter().take(20).map(|o| json!({ "id": o, "name": m.name_of(Kind::Object, o) })).collect();
                let id = print(b);
                let r = json!({ "id": id, "what": "broken", "rule": b.rule, "name": name, "why": rule.map(|r| r.why.clone()), "severity": b.severity, "text": b.text.plain(), "objects": objects });
                (id, (name, r.as_object().cloned().unwrap_or_default()))
            });
            all.collect()
        };
        let time = self.now();
        self.store.all(|t| {
            // somebody else looked meanwhile
            if t.query_row("SELECT seq FROM rules_looked WHERE landscape = ?", [landscape], |r| r.get::<_, i64>(0)).optional()? != before {
                return Ok(());
            }
            let was: BTreeMap<String, (String, String)> = match before {
                None => {
                    t.execute("DELETE FROM rules_broken WHERE landscape = ?", [landscape])?;
                    BTreeMap::new()
                }
                Some(_) => t.prepare_cached("SELECT print, name, record FROM rules_broken WHERE landscape = ?")?.query_map([landscape], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?.collect::<rusqlite::Result<_>>()?,
            };
            t.execute("INSERT INTO rules_looked (landscape, seq) VALUES (?, ?) ON CONFLICT (landscape) DO UPDATE SET seq = excluded.seq", params![landscape, seq])?;
            let gone: Vec<(String, String, Map<String, Value>)> = was.iter().filter(|(k, _)| !now.contains_key(*k)).map(|(k, (n, r))| (k.clone(), n.clone(), serde_json::from_str(r).unwrap_or_default())).collect();
            for (k, ..) in gone.iter().filter(|_| all_told || was.len() > 2 * MOST) {
                t.prepare_cached("DELETE FROM rules_broken WHERE landscape = ? AND print = ?")?.execute([landscape, k])?;
            }
            let new: Vec<_> = now.iter().filter(|(k, _)| !was.contains_key(*k)).collect();
            for (k, (n, r)) in &new {
                t.prepare_cached("INSERT INTO rules_broken (landscape, print, name, record) VALUES (?, ?, ?, ?)")?.execute(params![landscape, k, n, serde_json::to_string(r)?])?;
            }
            if before.is_none() {
                return Ok(());
            }
            let by: Option<String> = t.query_row("SELECT user FROM changes WHERE landscape = ? AND seq = ?", params![landscape, seq], |r| r.get(0)).optional()?.flatten();
            let broken = new.iter().take(AT_ONCE).map(|(k, (n, r))| Tale { kind: ("violation", "created"), id: k, name: n, record: r.clone(), before: None, texts: None });
            // that it isn't told any more doesn't mean that it's as it should be
            let what = |k: &String, r: &Map<String, Value>| match r.get("rule").and_then(Value::as_str).and_then(|r| m.landscape.rules.get(r)) {
                Some(r) if !r.off => if left.contains(k) { "left" } else { "kept" },
                _ => "unchecked",
            };
            let after = |k: &String, r: &Map<String, Value>| { let mut r = r.clone(); r.insert("what".into(), json!(what(k, &r))); r };
            let kept = gone.iter().filter(|_| all_told).take(AT_ONCE).map(|(k, n, r)| Tale { kind: ("violation", "deleted"), id: k, name: n, record: after(k, r), before: None, texts: None });
            tell_all(t, landscape, by.as_deref(), &broken.chain(kept).collect::<Vec<_>>(), time)
        })
    }
}

/// Looks for as long as the server runs.
pub async fn run(s: Arc<Service>) {
    loop {
        s.usable().await;
        let t = s.clone();
        if let Err(e) = crate::api::apart(move || t.look_at_rules()).await {
            eprintln!("rules: {e}");
        }
        tokio::time::sleep(Duration::from_secs(20)).await;
    }
}

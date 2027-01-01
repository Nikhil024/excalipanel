//! Findings as a chapter of a report.

use super::findings::{Finding, Rule, findings};
use super::report::{Bit, Piece, Report, Section};
use super::{Graph, Id, Kind, Model, Scope, exchange, select};

impl Report {
    /// Adds what's worth a look in the same part of the model at the end. What was left as it is comes after that, with the reasons.
    pub fn add_findings(&mut self, m: &Model, g: &Graph, scope: &Scope) {
        let Some(s) = select(m, scope) else { return };
        let mut all = findings(m, g, None);
        all.retain(|f| f.objects.first().map_or(*scope == Scope::Landscape, |o| s.objects.contains(o)));
        let (open, left): (Vec<Finding>, Vec<Finding>) = all.into_iter().partition(|f| f.left.is_none());
        let say = |x: &str| if self.redact { exchange::redacted(x) } else { x.to_string() };
        let text = |x: &str| vec![Bit::Text(say(x))];
        let part = |id: &Id| {
            let name = say(&m.name_of(Kind::Object, id));
            if self.anchor(Kind::Object, id).is_some() { Bit::To(Kind::Object, id.clone(), name) } else { Bit::Text(name) }
        };
        let parts = |f: &Finding| -> Vec<Bit> {
            let mut out = vec![];
            if let Some(c) = f.channel.as_ref().filter(|c| self.anchor(Kind::Channel, c).is_some()) {
                out.push(Bit::To(Kind::Channel, c.clone(), say(&m.name_of(Kind::Channel, c))));
                out.extend((!f.objects.is_empty()).then(|| Bit::Text(", ".into())));
            }
            for (i, o) in f.objects.iter().take(6).enumerate() {
                out.extend((i > 0).then(|| Bit::Text(", ".into())));
                out.push(part(o));
            }
            out.extend((f.objects.len() > 6).then(|| Bit::Text(format!(" and {} more", f.objects.len() - 6))));
            out
        };
        let head = |l: &[&str]| -> Vec<Vec<Bit>> { l.iter().map(|x| vec![Bit::Text(x.to_string())]).collect() };
        let mut out = vec![Section { level: 1, title: "Findings".into(), about: None, body: vec![] }];
        let about = "What's worth a look in how things are put together. It's worked out from the model by fixed rules, and none of it has to be wrong.";
        out[0].body.push(Piece::Line(text(if open.is_empty() { "Nothing was found." } else { about })));
        for r in Rule::ALL {
            let l: Vec<&Finding> = open.iter().filter(|f| f.rule == r).collect();
            let Some(first) = l.first() else { continue };
            let owned = l.iter().any(|f| f.team.is_some());
            let titles = ["Severity", "What", "Why", "Where", "Looked after by"];
            let mut rows = vec![head(&titles[..if owned { 5 } else { 4 }])];
            for f in &l {
                let mut row = vec![text(f.severity.name()), text(&f.title(m).plain()), text(&f.why.plain()), parts(f)];
                if owned {
                    row.push(f.team.as_ref().map(|t| text(&m.name_of(Kind::Team, t))).unwrap_or_default());
                }
                rows.push(row);
            }
            let advice = Piece::Line(text(&first.advice().plain()));
            out.push(Section { level: 2, title: r.name().into(), about: None, body: vec![advice, Piece::Table(rows)] });
        }
        if !left.is_empty() {
            let mut rows = vec![head(&["What", "Why it stays", "Said by"])];
            for f in &left {
                let l = f.left.clone().unwrap_or_default();
                rows.push(vec![text(&f.title(m).plain()), text(&l.reason), text(&l.author)]);
            }
            out.push(Section { level: 2, title: "Left as they are".into(), about: None, body: vec![Piece::Table(rows)] });
        }
        // before what's only named in here
        let at = self.sections.iter().position(|s| s.level == 1 && s.title == "Not in here" && s.about.is_none()).unwrap_or(self.sections.len());
        self.sections.splice(at..at, out);
    }
}

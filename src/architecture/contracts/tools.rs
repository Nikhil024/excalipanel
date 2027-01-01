//! What a server of the Model Context Protocol says that it can do, as it answers `tools/list`.

use super::node::Node;
use super::schema::Schemas;
use super::{Group, Item, Outline, Part, Trouble, Way, brief};

/// The list of tools, wherever it is: by itself, or in the whole answer.
pub(super) fn list(n: &Node) -> Option<&[Node]> {
    let is = |l: &Node| matches!(l, Node::List(l) if l.iter().all(|t| !t.get("name").text().is_empty()));
    [n.get("tools"), n.get("result").get("tools")].into_iter().find(|l| is(l)).map(Node::list)
}

pub(super) fn read(n: &Node) -> Result<Outline, Trouble> {
    let Some(tools) = list(n) else {
        return Err(Trouble::new(None, "It needs a list with the name `tools`, each with a name"));
    };
    let mut o = Outline { language: "MCP".into(), title: n.get("serverInfo").get("name").text().into(), version: n.get("serverInfo").get("version").text().into(), ..Default::default() };
    let mut g = Group { name: "Tools".into(), ..Default::default() };
    let mut budget = super::Budget::default();
    for t in tools {
        if !budget.item() {
            break;
        }
        // what refers to something means its own schema
        let mut part = |key: &str, name: &str, way: Way, o: &mut Outline| {
            let x = t.get(key);
            if !x.is_map() {
                return None;
            }
            let mut s = Schemas::new(x, false);
            s.budget = std::mem::take(&mut budget);
            let mut fields = s.fields(x, 0);
            if fields.is_empty() && x.get("type").text() != "object" {
                fields = s.whole("value", x, true);
            }
            budget = std::mem::take(&mut s.budget);
            let mut said = Outline::default();
            s.finish(&mut said);
            for n in said.notes {
                if o.notes.len() < 20 && !o.notes.contains(&n) {
                    o.notes.push(n);
                }
            }
            Some(Part { name: name.into(), way, about: String::new(), fields, forms: vec![], optional: false })
        };
        let parts = [part("inputSchema", "Takes", Way::In, &mut o), part("outputSchema", "Gives", Way::Out, &mut o)].into_iter().flatten().collect();
        let hints = t.get("annotations");
        let mut says = vec![];
        for (key, yes) in [("readOnlyHint", "It says that it only reads."), ("destructiveHint", "It says that it can destroy something."), ("openWorldHint", "It says that it reaches others outside.")] {
            if hints.get(key).is_true() {
                says.push(yes);
            }
        }
        let title = if t.get("title").text().is_empty() { hints.get("title").text() } else { t.get("title").text() };
        let about = [t.get("description").text(), &says.join(" ")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n");
        g.items.push(Item { verb: "tool".into(), name: t.get("name").text().into(), summary: brief(title), about: brief(&about), old: false, parts });
    }
    o.groups.push(g);
    o.cut(&budget);
    Ok(o)
}

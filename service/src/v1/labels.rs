//! What things are told apart by: tags, technologies and teams. Tags are a landscape's own. Technologies and teams are kept by the
//! organization, and a landscape knows those that something in it has.

use super::call::by_name;
use super::records;
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result};
use crate::keys::Level;
use crate::library::{NewTechnology, Own};
use crate::policy::Access;
use crate::teams::{self, NewTeam, Owned, TeamInfo, is_color};
use axum::http::Method;
use base64::Engine;
use excalidraw_rs::architecture::radar::{Area, Ring, Verdict};
use excalidraw_rs::architecture::technologies::{self, CATALOG, Known, in_model};
use excalidraw_rs::architecture::{Command, Id, Kind, Model, ObjectKind, Record, Tag, TagGroup, Technology, plain_name};
use excalidraw_rs::model::FileData;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

// ------------------------------------------------- how technologies and teams get into a landscape

/// What a landscape has to know first, before something in it can have these technologies and teams.
#[derive(Default)]
pub struct Brought {
    pub commands: Vec<Command>,
    /// Those of the catalog have another id in each landscape.
    called: HashMap<Id, Id>,
}

impl Brought {
    pub fn all(&self, l: Vec<Id>) -> Vec<Id> {
        let mut out: Vec<Id> = vec![];
        for i in l {
            let to = self.called.get(&i).cloned();
            // two names for the same are one, and what's there twice for another reason is for the model to say
            if to.is_none() || !out.contains(to.as_ref().unwrap_or(&i)) {
                out.push(to.unwrap_or(i));
            }
        }
        out
    }

    /// The same for the one whose icon something has.
    pub fn one(&self, m: &Model, i: Id) -> Id {
        let known = || technologies::find(&i).filter(|_| !m.technologies.contains_key(&i)).and_then(|k| in_model(m, k)).map(|t| t.id.clone());
        self.called.get(&i).cloned().or_else(known).unwrap_or(i)
    }
}

/// The id of something of the catalog in a landscape. It goes by what it is, so that two who add it at once add the same.
fn id_in(landscape: &str, m: &Model, key: &str) -> Id {
    let free = |i: &Id| Kind::ALL.iter().all(|k| m.get(*k, i).is_none());
    (0..).map(|n: u32| Id::from(&crate::print_of(&format!("{landscape} {key} {n}"))[..24])).find(free).unwrap_or_default()
}

/// Whoever gives something a technology or a team can choose from what the app offers too: what the landscape knows, what the
/// organization has, and what everybody has. It gets into the landscape as the app does it, along with what has it. What isn't there, or is
/// somebody else's, stays as it is, and the model says no to it.
pub fn bring(c: &Call, landscape: &str, m: &Model, technologies: &[Id], teams: &[Id]) -> Result<Brought> {
    let mut b = Brought::default();
    let mut new: Vec<&Id> = technologies.iter().filter(|t| !m.technologies.contains_key(*t)).collect();
    new.sort();
    new.dedup();
    if !new.is_empty() {
        let (own, common) = c.s.technologies(&c.key.organization, &c.key.id)?;
        for id in new {
            let theirs = own.iter().find(|t| t.id == *id).map(|t| (t, Some((c.key.organization.as_str(), c.key.id.as_str()))));
            if let Some((t, whose)) = theirs.or_else(|| common.iter().find(|t| t.id == *id).map(|t| (t, None))) {
                let mut r = Technology { id: t.id.clone(), name: t.name.clone(), description: t.description.clone(), url: t.url.clone(), area: t.area, ..Default::default() };
                if t.picture {
                    // it's there before what shows it
                    let f = FileData::from_bytes("image/png", &c.s.technology_picture(whose, id)?);
                    c.s.store.put_image(landscape, &f)?;
                    (r.icon, r.custom) = (f.id, true);
                }
                b.commands.push(Command::Put { record: Record::Technology(r.into()) });
            } else if let Some(k) = technologies::find(id) {
                let there = in_model(m, k).map(|t| t.id.clone());
                let to = there.unwrap_or_else(|| {
                    let r = k.record(id_in(landscape, m, k.key));
                    let id = r.id.clone();
                    b.commands.push(Command::Put { record: Record::Technology(r.into()) });
                    id
                });
                b.called.insert(id.clone(), to);
            }
        }
    }
    let mut new: Vec<&Id> = teams.iter().filter(|t| !m.teams.contains_key(*t)).collect();
    new.sort();
    new.dedup();
    if !new.is_empty() {
        let mut all = teams::records(&c.s.store.db(), &c.key.organization)?;
        b.commands.extend(new.into_iter().filter_map(|t| all.remove(t)).map(|t| Command::Put { record: Record::Team(t.into()) }));
    }
    Ok(b)
}

/// The same for fields that are to be changed.
pub fn bring_for(c: &Call, landscape: &str, m: &Model, fields: &mut Map<String, Value>) -> Result<Vec<Command>> {
    let list = |k: &str| -> Vec<Id> { fields.get(k).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(Id::from).collect() };
    let (technologies, teams) = (list("technologies"), list("teams"));
    let b = bring(c, landscape, m, &technologies, &teams)?;
    if let Some(v) = fields.get_mut("technologies").filter(|v| v.is_array()) {
        *v = json!(b.all(technologies));
    }
    if let Some(Value::String(i)) = fields.get_mut("icon") {
        *i = b.one(m, i.clone());
    }
    Ok(b.commands)
}

// ----------------------------------------------------------------------------------- tags

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewTagGroup {
    id: Option<Id>,
    name: String,
    /// The name of one of the app's icons, such as `tag`, `shield`, `warning`, `lock`, `star`, `flag`, `cloud`, `people` or `money`.
    #[serde(default)]
    icon: String,
    /// Where it is among the others. Without it it's the last.
    order: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct TagGroupFields {
    name: Option<String>,
    icon: Option<String>,
    order: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichTag {
    group: Option<Id>,
    /// Words in its name.
    text: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewTag {
    id: Option<Id>,
    name: String,
    group: Id,
    /// As in `#a5d8ff`, or empty.
    #[serde(default)]
    color: String,
    /// Where it is in its group. Without it it's the last.
    order: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TagFields {
    name: Option<String>,
    group: Option<Id>,
    color: Option<String>,
    #[allow(dead_code)]
    order: Option<f64>,
}

fn color(c: &str) -> Result<()> {
    if is_color(c) { Ok(()) } else { Err(Error::Bad("The color has to be like #1971c2.".into())) }
}

/// The app doesn't let two in the same group have the same name either, as nobody could tell them apart.
fn free<'a>(name: &str, id: &str, others: impl Iterator<Item = (&'a Id, &'a String)>) -> Result<()> {
    let taken = others.into_iter().any(|(i, n)| i != id && plain_name(n) == plain_name(name));
    if taken { Err(Error::Conflict(format!("There's already one called “{name}”."))) } else { Ok(()) }
}

fn free_group(m: &Model, name: &str, id: &str) -> Result<()> {
    free(name, id, m.tag_groups.values().map(|g| (&g.id, &g.name)))
}

fn free_tag(m: &Model, name: &str, id: &str, group: &str) -> Result<()> {
    free(name, id, m.tags.values().filter(|t| t.group == group).map(|t| (&t.id, &t.name)))
}

fn last(all: impl Iterator<Item = f64>) -> f64 {
    all.map(|o| o + 1.0).fold(0.0, f64::max)
}

/// Changes a tag or a group of them, once `fine` has looked at what it would be.
fn change(c: &Call, kind: Kind, name: &str, label: &str, fields: Map<String, Value>, fine: impl FnOnce(&Model, &str) -> Result<()>) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id(name)?);
    c.change(&l, label, |m| {
        records::found(m, kind, &id)?;
        fine(m, &id)?;
        Ok(vec![Command::Patch { kind, id: id.clone(), fields }])
    })?;
    let (v, r) = records::after(c, &l, kind, &id)?;
    Ok(Answer::json(v)?.of_revision(r))
}

fn tag_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/tag-groups", "tagGroups.list", "Lists the groups of tags by name").like(&["tags/groups/list"]).lists::<TagGroup>().at()
            .does(|c| records::list(c, |m| Ok(m.tag_groups.values().cloned().collect()), |g: &TagGroup| (&g.name, &g.id))),
        op(Method::GET, "/landscapes/{landscape}/tag-groups/{group}", "tagGroups.get", "Gives a group of tags").like(&["tags/groups/get"]).gives::<TagGroup>().at()
            .does(|c| records::get(c, Kind::TagGroup, "group")),
        op(Method::POST, "/landscapes/{landscape}/tag-groups", "tagGroups.create", "Adds a group of tags").like(&["tags/groups/create"]).body::<NewTagGroup>().gives::<TagGroup>().at()
            .does(|c| {
                let n: NewTagGroup = c.body()?;
                records::create(c, Kind::TagGroup, n.id.as_deref(), &format!("Add tag group {}", n.name), |m, id| {
                    free_group(m, &n.name, &id)?;
                    let order = n.order.unwrap_or_else(|| last(m.tag_groups.values().map(|g| g.order)));
                    let g = TagGroup { id, name: n.name.clone(), icon: n.icon.clone(), order, ..Default::default() };
                    Ok(vec![Command::Put { record: Record::TagGroup(g.into()) }])
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/tag-groups/{group}", "tagGroups.update", "Changes some fields of a group of tags").like(&["tags/groups/update"]).body::<TagGroupFields>().gives::<TagGroup>().at()
            .does(|c| {
                let n: TagGroupFields = c.body()?;
                change(c, Kind::TagGroup, "group", "Change a tag group", c.fields::<TagGroupFields>()?, |m, id| n.name.as_ref().map_or(Ok(()), |n| free_group(m, n, id)))
            }),
        op(Method::DELETE, "/landscapes/{landscape}/tag-groups/{group}", "tagGroups.delete", "Deletes a group with its tags. What had them stays").like(&["tags/groups/delete"]).at()
            .does(|c| records::delete(c, Kind::TagGroup, "group", "Delete a tag group")),
        op(Method::GET, "/landscapes/{landscape}/tags", "tags.list", "Lists tags by name").like(&["tags/list"]).query::<WhichTag>().lists::<Tag>().at()
            .does(|c| {
                let w: WhichTag = c.query()?;
                let text = plain_name(w.text.as_deref().unwrap_or_default());
                let fits = |t: &Tag| w.group.as_ref().is_none_or(|g| t.group == *g) && plain_name(&t.name).contains(&text);
                records::list(c, |m| Ok(m.tags.values().filter(|t| fits(t)).cloned().collect()), |t: &Tag| (&t.name, &t.id))
            }),
        op(Method::GET, "/landscapes/{landscape}/tags/{tag}", "tags.get", "Gives a tag").like(&["tags/get"]).gives::<Tag>().at().does(|c| records::get(c, Kind::Tag, "tag")),
        op(Method::POST, "/landscapes/{landscape}/tags", "tags.create", "Adds a tag to a group").like(&["tags/create"]).body::<NewTag>().gives::<Tag>().at()
            .does(|c| {
                let n: NewTag = c.body()?;
                color(&n.color)?;
                records::create(c, Kind::Tag, n.id.as_deref(), &format!("Add tag {}", n.name), |m, id| {
                    free_tag(m, &n.name, &id, &n.group)?;
                    let order = n.order.unwrap_or_else(|| last(m.tags.values().filter(|t| t.group == n.group).map(|t| t.order)));
                    let t = Tag { id, name: n.name.clone(), group: n.group.clone(), color: n.color.clone(), order, ..Default::default() };
                    Ok(vec![Command::Put { record: Record::Tag(t.into()) }])
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/tags/{tag}", "tags.update", "Changes some fields of a tag, or puts it into another group").like(&["tags/update"]).body::<TagFields>().gives::<Tag>().at()
            .does(|c| {
                let n: TagFields = c.body()?;
                color(n.color.as_deref().unwrap_or_default())?;
                change(c, Kind::Tag, "tag", "Change a tag", c.fields::<TagFields>()?, |m, id| {
                    let now = &m.tags[id];
                    if n.name.is_none() && n.group.is_none() { Ok(()) } else { free_tag(m, n.name.as_ref().unwrap_or(&now.name), id, n.group.as_ref().unwrap_or(&now.group)) }
                })
            }),
        op(Method::DELETE, "/landscapes/{landscape}/tags/{tag}", "tags.delete", "Deletes a tag. What had it stays").like(&["tags/delete"]).at()
            .does(|c| records::delete(c, Kind::Tag, "tag", "Delete a tag")),
    ]
}

// --------------------------------------------------------------------------- technologies

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum TechnologySource {
    /// It comes with the app.
    BuiltIn,
    /// All organizations of this server have it.
    Common,
}

/// A technology that everybody can use. Its id can be given to an object or a connection of any landscape.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct CatalogTechnology {
    id: Id,
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    description: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    url: String,
    source: TechnologySource,
    /// Such as `Database`. Only of those that come with the app, and so are the next two.
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<&'static str>,
    /// What's on its badge.
    #[serde(skip_serializing_if = "Option::is_none")]
    letters: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<&'static str>,
    /// Whether it has a picture, under `…/picture`.
    picture: bool,
}

impl From<&Known> for CatalogTechnology {
    fn from(k: &Known) -> Self {
        let text = String::from;
        CatalogTechnology { id: text(k.key), name: text(k.name), description: text(k.about), url: text(k.url), source: TechnologySource::BuiltIn, category: Some(k.category), letters: Some(k.letters), color: Some(k.color()), picture: false }
    }
}

impl From<Own> for CatalogTechnology {
    fn from(o: Own) -> Self {
        CatalogTechnology { id: o.id, name: o.name, description: o.description, url: o.url, source: TechnologySource::Common, category: None, letters: None, color: None, picture: o.picture }
    }
}

fn offered(c: &Call) -> Result<Vec<CatalogTechnology>> {
    let (_, common) = c.s.technologies(&c.key.organization, &c.key.id)?;
    Ok(CATALOG.iter().map(CatalogTechnology::from).chain(common.into_iter().map(CatalogTechnology::from)).collect())
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichCatalogTechnology {
    /// Words in its name, category or description.
    text: Option<String>,
    category: Option<String>,
    source: Option<TechnologySource>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichTechnology {
    /// Words in its name or description.
    text: Option<String>,
}

/// One that the organization has for itself.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewOrganizationTechnology {
    name: String,
    #[serde(default)]
    description: String,
    /// A page about it.
    #[serde(default)]
    url: String,
    /// In base64: a PNG, JPEG, GIF, WebP, BMP or SVG of up to 4 MB. It can also be sent as it is, to `…/picture`.
    #[serde(default)]
    picture: String,
    /// What it's for, if that isn't known by its name.
    area: Option<Area>,
    /// What the organization decided about it.
    ring: Option<Ring>,
    /// Why it was decided. Only along with `ring`.
    why: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct OrganizationTechnologyFields {
    name: Option<String>,
    description: Option<String>,
    url: Option<String>,
    /// In base64. Null or empty takes it away.
    picture: Option<String>,
    /// What it's for. Null to go by what's known of it.
    area: Option<Area>,
    /// What the organization decided about it. Null takes it back.
    ring: Option<Ring>,
    /// Why it was decided. Only along with `ring`.
    why: Option<String>,
}

/// The bytes of a PNG, JPEG, GIF, WebP, BMP or SVG.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct Picture(#[schemars(with = "String")] ());

/// One that a landscape gets for itself. It has no picture.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewLandscapeTechnology {
    id: Option<Id>,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    url: String,
    /// Where its documentation is.
    #[serde(default)]
    docs: String,
    /// Where it says what's new in it.
    #[serde(default)]
    news: String,
    /// What it's for, if that isn't known by its name.
    area: Option<Area>,
    /// What was decided about it for this landscape.
    verdict: Option<Verdict>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct LandscapeTechnologyFields {
    name: Option<String>,
    description: Option<String>,
    url: Option<String>,
    docs: Option<String>,
    news: Option<String>,
    area: Option<Area>,
    verdict: Option<Verdict>,
}

fn says(text: &Option<String>, texts: &[&str]) -> bool {
    text.as_deref().unwrap_or_default().split_whitespace().all(|w| texts.iter().any(|t| plain_name(t).contains(&plain_name(w))))
}

fn own(c: &Call, organization: &str, id: &str) -> Result<Own> {
    c.s.technologies(organization, &c.key.id)?.0.into_iter().find(|t| t.id == id).ok_or(Error::NotFound)
}

fn change_own(c: &Call, n: NewTechnology) -> Result<Answer> {
    let (o, t) = (c.id("organization")?, c.id("technology")?);
    c.s.change_technology(&o, &c.key.id, &t, &n)?;
    Answer::json(own(c, &o, &t)?)
}

fn technology_operations() -> Vec<Operation> {
    let png: &[&str] = &["image/png"];
    vec![
        // ------------------------------------------------------- what everybody has
        op(Method::GET, "/technologies", "catalog.list", "Lists the technologies that everybody can use, by name").like(&["catalog/technologies/list", "catalog/technologies/list-select"])
            .query::<WhichCatalogTechnology>().lists::<CatalogTechnology>().does(|c| {
                let w: WhichCatalogTechnology = c.query()?;
                let fits = |t: &CatalogTechnology| {
                    says(&w.text, &[&t.name, t.category.unwrap_or_default(), &t.description])
                        && w.category.as_ref().is_none_or(|x| t.category.is_some_and(|c| c.eq_ignore_ascii_case(x)))
                        && w.source.is_none_or(|s| t.source == s)
                };
                c.page(offered(c)?.into_iter().filter(fits).map(|t| (by_name(&t.name, &t.id), t)))
            }),
        op(Method::GET, "/technologies/{technology}", "catalog.get", "Gives a technology that everybody can use").like(&["catalog/technologies/get"]).gives::<CatalogTechnology>().does(|c| {
            let id = c.id("technology")?;
            Answer::json(offered(c)?.into_iter().find(|t| t.id == id).ok_or(Error::NotFound)?)
        }),
        op(Method::GET, "/technologies/{technology}/picture", "catalog.picture", "Gives the picture of a technology that all organizations here have").gives_file(png)
            .does(|c| Ok(Answer::file("image/png", "picture.png", c.s.technology_picture(None, &c.id("technology")?)?))),
        // --------------------------------------------------- what an organization has
        op(Method::GET, "/organizations/{organization}/technologies", "technologies.list", "Lists the technologies that only the organization has, by name").like(&["organizations/technologies/list"])
            .query::<WhichTechnology>().lists::<Own>().does(|c| {
                let (o, w) = (c.id("organization")?, c.query::<WhichTechnology>()?);
                let all = c.s.technologies(&o, &c.key.id)?.0;
                c.page(all.into_iter().filter(|t| says(&w.text, &[&t.name, &t.description])).map(|t| (by_name(&t.name, &t.id), t)))
            }),
        op(Method::GET, "/organizations/{organization}/technologies/{technology}", "technologies.get", "Gives a technology of the organization").like(&["organizations/technologies/get"]).gives::<Own>()
            .does(|c| Answer::json(own(c, &c.id("organization")?, &c.id("technology")?)?)),
        op(Method::POST, "/organizations/{organization}/technologies", "technologies.create", "Adds a technology that only the organization has").like(&["organizations/technologies/create"])
            .needs(Level::Admin).body::<NewOrganizationTechnology>().gives::<Own>().most(8).does(|c| {
                let (o, n) = (c.id("organization")?, c.body::<NewOrganizationTechnology>()?);
                let id = c.s.add_technology(&o, &c.key.id, &NewTechnology { name: Some(n.name), description: Some(n.description), url: Some(n.url), picture: Some(n.picture), area: n.area.map(|a| a.id().into()), ring: n.ring.map(|r| r.id().into()), why: n.why })?;
                Answer::made(own(c, &o, &id)?)
            }),
        op(Method::PATCH, "/organizations/{organization}/technologies/{technology}", "technologies.update", "Changes some fields of a technology. Landscapes that have it keep it as it was")
            .like(&["organizations/technologies/update"]).needs(Level::Admin).body::<OrganizationTechnologyFields>().gives::<Own>().most(8).does(|c| {
                let given = c.fields::<OrganizationTechnologyFields>()?;
                let n: OrganizationTechnologyFields = c.body()?;
                // null is what's there by default, which is nothing
                let of = |k: &str, v: Option<String>| v.or_else(|| given.contains_key(k).then(String::new));
                change_own(c, NewTechnology { name: of("name", n.name), description: of("description", n.description), url: of("url", n.url), picture: of("picture", n.picture), area: of("area", n.area.map(|a| a.id().into())), ring: of("ring", n.ring.map(|r| r.id().into())), why: n.why })
            }),
        op(Method::DELETE, "/organizations/{organization}/technologies/{technology}", "technologies.delete", "Takes a technology out of the list. Landscapes that have it keep it")
            .like(&["organizations/technologies/delete"]).needs(Level::Admin).does(|c| {
                c.s.delete_technology(&c.id("organization")?, &c.key.id, &c.id("technology")?)?;
                Ok(Answer::Nothing)
            }),
        op(Method::GET, "/organizations/{organization}/technologies/{technology}/picture", "technologies.picture", "Gives the picture of a technology of the organization").gives_file(png)
            .does(|c| {
                let o = c.id("organization")?;
                Ok(Answer::file("image/png", "picture.png", c.s.technology_picture(Some((&o, &c.key.id)), &c.id("technology")?)?))
            }),
        op(Method::PUT, "/organizations/{organization}/technologies/{technology}/picture", "technologies.setPicture", "Gives a technology of the organization a picture, which is sent as it is")
            .like(&["catalog/technologies/create-signed-icon-url"]).needs(Level::Admin).takes_file::<Picture>("image/*").gives::<Own>().most(8).does(|c| {
                if c.body.is_empty() {
                    return Err(Error::Bad("There's no picture in what was sent.".into()));
                }
                change_own(c, NewTechnology { picture: Some(base64::engine::general_purpose::STANDARD.encode(&c.body)), ..Default::default() })
            }),
        // ------------------------------------------------------ what a landscape knows
        op(Method::GET, "/landscapes/{landscape}/technologies", "landscapeTechnologies.list", "Lists the technologies that a landscape knows, by name").query::<WhichTechnology>().lists::<Technology>().at()
            .does(|c| {
                let w: WhichTechnology = c.query()?;
                records::list(c, |m| Ok(m.technologies.values().filter(|t| says(&w.text, &[&t.name, &t.description])).cloned().collect()), |t: &Technology| (&t.name, &t.id))
            }),
        op(Method::GET, "/landscapes/{landscape}/technologies/{technology}", "landscapeTechnologies.get", "Gives a technology that a landscape knows").gives::<Technology>().at()
            .does(|c| records::get(c, Kind::Technology, "technology")),
        op(Method::POST, "/landscapes/{landscape}/technologies", "landscapeTechnologies.create", "Adds a technology that only this landscape has").body::<NewLandscapeTechnology>().gives::<Technology>().at()
            .does(|c| {
                let n: NewLandscapeTechnology = c.body()?;
                records::create(c, Kind::Technology, n.id.as_deref(), &format!("Add technology {}", n.name), |m, id| {
                    free(&n.name, &id, m.technologies.values().map(|t| (&t.id, &t.name)))?;
                    let t = Technology { id, name: n.name.clone(), description: n.description.clone(), url: n.url.clone(), docs: n.docs.clone(), news: n.news.clone(), area: n.area, verdict: n.verdict.clone(), ..Default::default() };
                    Ok(vec![Command::Put { record: Record::Technology(t.into()) }])
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/technologies/{technology}", "landscapeTechnologies.update", "Changes some fields of a technology in a landscape").body::<LandscapeTechnologyFields>().gives::<Technology>().at()
            .does(|c| records::update::<LandscapeTechnologyFields>(c, Kind::Technology, "technology", "Change a technology")),
        op(Method::DELETE, "/landscapes/{landscape}/technologies/{technology}", "landscapeTechnologies.delete", "Takes a technology out of a landscape, and off all that has it").at()
            .does(|c| records::delete(c, Kind::Technology, "technology", "Delete a technology")),
    ]
}

// ---------------------------------------------------------------------------------- teams

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TeamFields {
    name: Option<String>,
    /// As in `#1971c2`, or empty.
    color: Option<String>,
    description: Option<String>,
    /// What everybody in it may do, by landscape: `view` or `edit`. Null takes that away, and landscapes that are left out stay as they are.
    #[serde(default)]
    grants: BTreeMap<Id, Option<Access>>,
}

/// Who else gets what a team owns.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct TeamHeir {
    /// Another team. Without one what the deleted one owns has an owner less, and is open to all if that was the only one.
    heir: Option<Id>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichOwnedObject {
    landscape: Option<Id>,
    /// Whether only its teams change it.
    locked: Option<bool>,
    #[serde(rename = "type")]
    kind: Option<ObjectKind>,
}

/// An object that a team owns, and where that is.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct OwnedObject {
    landscape: Id,
    id: Id,
    name: String,
    kind: ObjectKind,
    /// Whether only its teams change it.
    locked: bool,
}

/// A landscape with something that a team owns.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct OwnedLandscape {
    id: Id,
    name: String,
    /// How many objects there it owns.
    objects: usize,
}

fn team(c: &Call, organization: &str, id: &str) -> Result<TeamInfo> {
    c.s.teams(organization, &c.key.id)?.into_iter().find(|t| t.id == id).ok_or(Error::NotFound)
}

fn member(c: &Call, is_in: bool) -> Result<Answer> {
    let (o, t) = (c.id("organization")?, c.id("team")?);
    c.s.set_team_member(&o, &c.key.id, &t, &c.id("user")?, is_in)?;
    Answer::json(team(c, &o, &t)?)
}

fn team_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/organizations/{organization}/teams", "teams.list", "Lists the teams by name, with who's in them").like(&["teams/list"]).lists::<TeamInfo>().does(|c| {
            let all = c.s.teams(&c.id("organization")?, &c.key.id)?;
            c.page(all.into_iter().map(|t| (by_name(&t.name, &t.id), t)))
        }),
        op(Method::GET, "/organizations/{organization}/teams/{team}", "teams.get", "Gives a team, with who's in it").like(&["teams/get"]).gives::<TeamInfo>()
            .does(|c| Answer::json(team(c, &c.id("organization")?, &c.id("team")?)?)),
        op(Method::POST, "/organizations/{organization}/teams", "teams.create", "Adds a team").like(&["teams/create"]).needs(Level::Admin).body::<TeamFields>().gives::<TeamInfo>().does(|c| {
            let n: TeamFields = c.body()?;
            Answer::made(c.s.add_team(&c.id("organization")?, &c.key.id, &NewTeam { name: n.name, color: n.color, description: n.description, grants: n.grants })?)
        }),
        op(Method::PATCH, "/organizations/{organization}/teams/{team}", "teams.update", "Changes some fields of a team, in all landscapes that know it").like(&["teams/update"]).needs(Level::Admin)
            .body::<TeamFields>().gives::<TeamInfo>().does(|c| {
                let (o, t, given, n) = (c.id("organization")?, c.id("team")?, c.fields::<TeamFields>()?, c.body::<TeamFields>()?);
                let of = |k: &str, v: Option<String>| v.or_else(|| given.contains_key(k).then(String::new));
                c.s.change_team(&o, &c.key.id, &t, &NewTeam { name: of("name", n.name), color: of("color", n.color), description: of("description", n.description), grants: n.grants })?;
                Answer::json(team(c, &o, &t)?)
            }),
        op(Method::DELETE, "/organizations/{organization}/teams/{team}", "teams.delete", "Deletes a team. What it owns can go to another one").like(&["teams/delete"]).needs(Level::Admin).query::<TeamHeir>()
            .does(|c| {
                c.s.delete_team(&c.id("organization")?, &c.key.id, &c.id("team")?, c.query::<TeamHeir>()?.heir.as_deref())?;
                Ok(Answer::Nothing)
            }),
        op(Method::PUT, "/organizations/{organization}/teams/{team}/members/{user}", "teams.addMember", "Puts somebody into a team").like(&["teams/update"]).needs(Level::Admin).gives::<TeamInfo>()
            .does(|c| member(c, true)),
        op(Method::DELETE, "/organizations/{organization}/teams/{team}/members/{user}", "teams.removeMember", "Takes somebody out of a team").like(&["teams/update"]).needs(Level::Admin).gives::<TeamInfo>()
            .does(|c| member(c, false)),
        op(Method::GET, "/organizations/{organization}/teams/{team}/objects", "teams.objects", "Lists the objects that a team owns, by name. Only those in landscapes that the key is for")
            .like(&["teams/list-model-objects"]).query::<WhichOwnedObject>().lists::<OwnedObject>().does(|c| {
                let w: WhichOwnedObject = c.query()?;
                let all = c.s.all_owned_by(&c.id("organization")?, &c.key.id, &c.id("team")?)?;
                let fits = |o: &Owned| w.locked.is_none_or(|l| o.locked == l) && w.kind.is_none_or(|k| o.kind == k);
                c.page(all.into_iter().filter(|h| w.landscape.as_ref().is_none_or(|l| h.landscape == *l)).flat_map(|h| {
                    let l = h.landscape;
                    h.objects.into_iter().filter(fits).map(|o| (by_name(&o.name, &format!("{l} {}", o.id)), OwnedObject { landscape: l.clone(), id: o.id, name: o.name, kind: o.kind, locked: o.locked })).collect::<Vec<_>>()
                }))
            }),
        op(Method::GET, "/organizations/{organization}/teams/{team}/landscapes", "teams.landscapes", "Lists the landscapes where a team owns something, by name. Only those that the key is for")
            .like(&["teams/list-landscapes"]).lists::<OwnedLandscape>().does(|c| {
                let all = c.s.all_owned_by(&c.id("organization")?, &c.key.id, &c.id("team")?)?;
                c.page(all.into_iter().map(|h| (by_name(&h.name, &h.landscape), OwnedLandscape { id: h.landscape, name: h.name, objects: h.count })))
            }),
    ]
}

pub fn operations() -> Vec<Operation> {
    tag_operations().into_iter().chain(technology_operations()).chain(team_operations()).collect()
}

//! A model at a command line, for people, builds and agents: what's in it, what something needs, whose a file is and why it's there,
//! whether the rules are kept, and the files that come of it. It works with a file, or with a landscape on a server if one is given.
//!
//! Nothing is sent anywhere without `--server`. The key only comes from the environment, and is in nothing that this writes.

mod check;
mod load;
mod runs;
mod server;
mod told;
mod work;

use excalidraw_rs::architecture::brief::{self, codeowners, with_block};
use excalidraw_rs::architecture::code::{self, tidy, typed};
use excalidraw_rs::architecture::hand::{Gone, Ways};
use excalidraw_rs::architecture::{Action, Graph, Id, Import, Kind, Known, Model, ObjectKind, Project, Session, Status, foreign, report, search, tools, would};
use load::{Loaded, Origin};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use told::{Ink, line};

/// What the program knows of what's around it.
pub struct Around<'a> {
    pub env: &'a dyn Fn(&str) -> Option<String>,
    pub here: &'a Path,
    pub color: bool,
}

/// What it says, and the number that it ends with.
#[derive(Debug, Default)]
pub struct Said {
    pub out: String,
    pub err: String,
    pub code: u8,
}

/// Why it ends, with the number for whoever called it.
#[derive(Debug)]
pub struct Stop(pub u8, pub String);

type Result<T> = std::result::Result<T, Stop>;

/// It was called wrongly.
const WRONG: u8 = 1;
/// A file is wrong, or missing.
const FILE: u8 = 2;
const REFUSED: u8 = 3;
const AWAY: u8 = 4;
/// Something was found that shouldn't be so.
const FOUND: u8 = 5;
/// A file isn't to be changed like that.
const STOPPED: u8 = 6;

fn wrongly(s: impl Into<String>) -> Stop {
    Stop(WRONG, s.into())
}

fn bad_file(s: impl Into<String>) -> Stop {
    Stop(FILE, s.into())
}

const HELP: &str = "\
excalipanel-cli: an architecture model at the command line

  excalipanel-cli <what> [<of what>] [options]

LOOK
  search <words>           what's in the model by these words
  show <name>              all about one thing. Its name, System/App, or its id
  needs <name>             what it needs and what needs it, with owners. --steps 3 for how far
  belongs <file>...        which objects files or folders are of, and who owns them
  why <file>[:<line>]      why it's there: objects, decisions, owners, rules, versions
  page <name or file>      what to know before changing it, as Markdown for agents

CHECK
  check                    the rules, the code against the model, and what's on hold
  codeowners               who owns which folders. --write puts it into CODEOWNERS,
                           --check only says whether it's as it should be

WHAT RUNS
  runs [<file>]            what runs in Kubernetes against an environment of the model
  runs push [<file>]       tells a server what runs. See excalipanel-cli help runs

CHANGE
  diff <file>              what a model in files would change
  apply <file>             the same, and changes it
  export                   the model as a file. See --as

FOR AGENTS THAT WRITE CODE
  brief <task>             what to know for it: whose it is, what was decided, rules, memories
  session start <task>     says what you're about to do, so that others see it
  session beat             you're still at it. Every 10 minutes is enough
  session finish <text>    what came of it. --left <text> for what's still to do
  session list             who works on what just now
  remember <sentence>      notes what others need to know. --about <name>, --kind pitfall
  recall <question>        what others noted about that
  guard <file>             what holds for a file before it's changed

  help <what>              more about one of these

WHERE THE MODEL IS
  --model <file>           a project (.excalipanel), a model written by hand, or one of
                           another tool. Without it one is looked for around here
  --server                 a landscape on a server. The address, its id and the key are in
                           EXCALIPANEL_ADDRESS, EXCALIPANEL_LANDSCAPE and EXCALIPANEL_KEY
  --draft <id>             with --server: a proposal

WHERE THE CODE IS
  --folder <folder>        the repository around here if it isn't given
  --repository <name>      which of the model's it is, if that can't be told

  --json                   for programs

It ends with 0 if all is well, 1 if it was called wrongly, 2 if a file is wrong, 3 if a
server refuses, 4 if it can't be reached, 5 if something was found, and 6 if guard says
that a file isn't to be changed like that.
";

fn more(what: &str) -> Option<&'static str> {
    Some(match what {
        "search" => "excalipanel-cli search <words>\n\n  All words have to fit, in names, places and texts. The best come first.\n\n  --most <n>    how many are listed, 20 if it isn't given\n",
        "show" => "excalipanel-cli show <name>\n\n  The name of an object, with what it's in where several have it: Shop/API. Or an id.\n",
        "needs" => "excalipanel-cli needs <name>\n\n  Everything that it needs, and everything that needs it, by how many steps that is away.\n  With each there's who owns it, which is who to ask or to tell.\n\n  --steps <n>    how far, 3 if it isn't given\n",
        "belongs" => "excalipanel-cli belongs <file>...\n\n  A file belongs to the most inner object whose folder or file has it. With - they're read\n  from what comes in, one in each line, as from git diff --name-only.\n",
        "why" => "excalipanel-cli why <file>[:<line>]\n\n  The objects that it belongs to, what was decided about them, who owns them, which rules\n  hold for it, and in which versions of the model they changed. Git knows who wrote a line.\n",
        "page" => "excalipanel-cli page <name or file>\n\n  One page of Markdown: what it is, where it is, whose it is, what's beside it, what was\n  decided, which rules it has to keep and which are broken already. Give it to an agent\n  before it changes something, or keep it in the repository.\n\n  -o <file>    writes it there\n",
        "check" => "\
excalipanel-cli check

  Rules about the model and about the code, places in the code that lead nowhere, and
  technologies that are on hold. Files are only read, and nothing is run or sent.

  --rules            only the rules
  --code             only the code against the model
  --changed <file>   only these files. Can be there several times. With - they're read from
                     what comes in, as from git diff --name-only
  --fail-on <what>   ends with 5 from this on: high (if it isn't given), medium, low, never
  --least <number>   ends with 5 if less than that of the model is in the code, 0 to 100
  --as <form>        text, json, sarif (2.1.0), github (annotations), gitlab (code quality)
  --all              also what's left as it is, with the reasons
  -o <file>          writes it there
",
        "codeowners" => "\
excalipanel-cli codeowners

  A block for CODEOWNERS, from the owners and the places in the model. Everything around
  the block stays as it is.

  --write                puts it into the file
  --check                ends with 5 if the file isn't as it should be
  --file <file>          which one, if it isn't in one of the usual places
  --organization <name>  what teams are called with: @name/team. If the description of a
                         team has something with an @ in it, that's what it's called
",
        "runs" => "\
excalipanel-cli runs [<file>...] --environment <name>
excalipanel-cli runs push [<file>...] --environment <name> --cluster <name>

  Reads what kubectl get deploy,sts,ds,cj,svc,ing -A -o json wrote, or manifests. Without
  a file, or with -, from what comes in. It's held against an environment: what's only
  running, what's only in the model, and what's different.

  With push it's told to the server that the variables name, for everybody there. A key
  that only tells of releases is enough. Names, images and counts are all that's sent.

  --environment <name>   which one of the model, by its name or its id
  --cluster <name>       what the cluster is called. What it told before is replaced
  --namespace <name>     only this one. Can be there several times. Without it it's all but
                         those of the cluster itself (kube-...)
  --in-cluster           asks the cluster that it runs in, as the account of its pod
  --exit-code            without push: ends with 5 if something isn't as in the model
  --all                  also what's left out
",
        "diff" => "\
excalipanel-cli diff <file>

  What the model would be with what's in the file: + is new, ~ changes, - goes. The model
  is what --model or --server say. For models written by hand, and all that can be imported.

  --remove     what's in none of the files any more goes, where they have a list of it.
               That's refused if it's more than a quarter of all there is
  --force      it goes however much it is
  --keep       only adds, and leaves as it is what's there
  --exit-code  ends with 5 if there's something to change
",
        "apply" => "excalipanel-cli apply <file>\n\n  Does what diff says. A project gets it as one change of its own with --model shop.excalipanel,\n  and a landscape with --server and a key that may do that.\n\n  --remove, --force and --keep are as for diff\n",
        "export" => "\
excalipanel-cli export

  --as <form>    yaml (by hand, if it isn't given), json (for programs), structurizr,
                 markdown, llms, project (.excalipanel)
  --ids          with yaml: an id beside each name, so that it can get another one
  --private      also paths, mail addresses and links with keys
  -o <file>      writes it there
",
        "session" => "\
excalipanel-cli session start <task>
excalipanel-cli session beat
excalipanel-cli session finish <what came of it>
excalipanel-cli session list

  Others see what you're about to do and where, and you get a page with what to know for it.
  That only asks for care. After 30 minutes without a word it ends by itself.

  start
    --about <name>     what it's about. Can be there several times. Without it and --in it's
                       found by the words of the task
    --in <file>        a file or a folder that you're going to change
    --alone            nobody else may work there meanwhile. Refused if somebody does
    --name <name>      what you're called. Else it's what EXCALIPANEL_AUTHOR says
  finish
    --left <text>      something that's still to do. Can be there several times
    --decision <id>    a decision that you made
    --memory <id>      a memory that you made
    --right <id>       a memory that turned out to be right, which confirms it
    --given-up         it didn't come to what was wanted
    --draft <id>       with --server: the proposal that you made
  list
    --all              also those that are over

  --session <id>     which one, if it isn't the last one that was begun in this folder.
                     EXCALIPANEL_SESSION does the same
",
        "remember" => "\
excalipanel-cli remember <one sentence>

  For what others need to know and what isn't in the model. Saying the same again confirms it.
  If there's something like it, nothing is noted, it's told, and it ends with 5. It's kept in
  the project (.excalipanel), or with --server beside the landscape.

  --text <text>      more about it, as Markdown. With - it's read from what comes in
  --about <name>     what it's about. Can be there several times. Without it, it's about all
  --kind <kind>      note (if it isn't given), convention or pitfall
  --replaces <id>    takes the place of an older one, which stays and says so
  --anyway           also if there's something like it
  --name <name>      who says it. Else it's what EXCALIPANEL_AUTHOR says
",
        "recall" => "excalipanel-cli recall <question>\n\n  What others noted that comes closest to it by its words. It's context and no rule.\n\n  --about <name>    only what's about this\n  --most <n>        how many, 5 if it isn't given\n",
        "brief" => "excalipanel-cli brief <task>\n\n  What one has to know for a task, as a page of Markdown: what it's about, whose that is,\n  what was decided, which rules hold, what's remembered, and who else works there.\n\n  --about <name>, --in <file>    as for session start\n  -o <file>                      writes it there\n",
        "guard" => "\
excalipanel-cli guard <file>
excalipanel-cli guard --hook

  Which rules hold for a file, who works there, and what's remembered about it. It ends with 6
  if the change would break a severe rule about code that isn't broken yet, or if somebody
  asked to work there alone. Everything else is only told. If it can't say anything itself,
  such as when there's no model or no server, it says so and ends with 0.

  --text <file|->    what's to be in the file, to look at that too. - reads what comes in
  --hook             for Claude Code: what comes in is what it gives a hook before it uses a
                     tool, and it ends with 2 if it's to stop. See service/examples/agents
  --session <id>     your own session, if it isn't the last one of this folder
",
        _ => return None,
    })
}

/// What was asked for.
#[derive(Default)]
struct Ask {
    what: String,
    of: Vec<String>,
    model: Option<String>,
    server: bool,
    draft: Option<String>,
    folder: Option<String>,
    repository: Option<String>,
    json: bool,
    form: Option<String>,
    output: Option<String>,
    steps: Option<usize>,
    most: Option<usize>,
    rules: bool,
    code: bool,
    changed: Vec<String>,
    fail_on: Option<String>,
    least: Option<u32>,
    all: bool,
    write: bool,
    check: bool,
    file: Option<String>,
    organization: String,
    remove: bool,
    force: bool,
    keep: bool,
    exit_code: bool,
    environment: Option<String>,
    cluster: Option<String>,
    namespaces: Vec<String>,
    in_cluster: bool,
    ids: bool,
    private: bool,
    help: bool,
    about: Vec<String>,
    within: Vec<String>,
    alone: bool,
    name: Option<String>,
    left: Vec<String>,
    decisions: Vec<String>,
    memories: Vec<String>,
    right: Vec<String>,
    given_up: bool,
    session: Option<String>,
    text: Option<String>,
    kind: Option<String>,
    replaces: Option<String>,
    anyway: bool,
    hook: bool,
}

fn read_args(args: &[String]) -> Result<Ask> {
    let mut a = Ask::default();
    let mut rest = args.iter();
    // it would be in the list of running programs, and in the log of a build
    if args.iter().any(|a| a.contains(server::KEY_STARTS) && a.len() > 30) {
        return Err(wrongly("There's a key among the arguments, where others can see it. Put it into EXCALIPANEL_KEY, and make a new one in place of it."));
    }
    let mut only_files = false;
    while let Some(x) = rest.next() {
        if only_files || !x.starts_with('-') || x == "-" {
            if a.what.is_empty() { a.what = x.clone() } else { a.of.push(x.clone()) }
            continue;
        }
        let (name, joined) = x.split_once('=').map_or((x.as_str(), None), |(a, b)| (a, Some(b.to_string())));
        let mut value = |what: &str| joined.clone().or_else(|| rest.next().cloned()).filter(|v| !v.is_empty()).ok_or_else(|| wrongly(format!("{name} needs {what}.")));
        let number = |v: String, name: &str| v.parse::<usize>().map_err(|_| wrongly(format!("{name} needs a number, and not {}.", line(&v))));
        match name {
            "--" => only_files = true,
            "--model" | "-m" => a.model = Some(value("a file")?),
            "--server" => a.server = true,
            "--draft" => a.draft = Some(value("the id of a proposal")?),
            "--folder" => a.folder = Some(value("a folder")?),
            "--repository" => a.repository = Some(value("the name of a repository")?),
            "--json" => a.json = true,
            "--as" | "--format" => a.form = Some(value("a form")?),
            "-o" | "--output" => a.output = Some(value("a file")?),
            "--steps" => a.steps = Some(number(value("a number")?, name)?),
            "--most" => a.most = Some(number(value("a number")?, name)?),
            "--rules" => a.rules = true,
            "--code" => a.code = true,
            "--changed" => a.changed.push(value("a file")?),
            "--fail-on" => a.fail_on = Some(value("high, medium, low or never")?),
            "--least" => a.least = Some(number(value("a number from 0 to 100")?, name)?.min(100) as u32),
            "--all" => a.all = true,
            "--write" => a.write = true,
            "--check" => a.check = true,
            "--file" => a.file = Some(value("a file")?),
            "--organization" => a.organization = value("a name")?,
            "--remove" => a.remove = true,
            "--force" => a.force = true,
            "--keep" => a.keep = true,
            "--exit-code" => a.exit_code = true,
            "--environment" => a.environment = Some(value("the name of an environment")?),
            "--cluster" => a.cluster = Some(value("a name")?),
            "--namespace" => a.namespaces.push(value("the name of a namespace")?),
            "--in-cluster" => a.in_cluster = true,
            "--ids" => a.ids = true,
            "--private" => a.private = true,
            "--about" => a.about.push(value("a name")?),
            "--in" => a.within.push(value("a file")?),
            "--alone" => a.alone = true,
            "--name" => a.name = Some(value("a name")?),
            "--left" => a.left.push(value("what's left to do")?),
            "--decision" => a.decisions.push(value("the id of a decision")?),
            "--memory" => a.memories.push(value("the id of a memory")?),
            "--right" => a.right.push(value("the id of a memory")?),
            "--given-up" => a.given_up = true,
            "--session" => a.session = Some(value("the id of a session")?),
            "--text" => a.text = Some(value("a text")?),
            "--kind" => a.kind = Some(value("note, convention or pitfall")?),
            "--replaces" => a.replaces = Some(value("the id of a memory")?),
            "--anyway" => a.anyway = true,
            "--hook" => a.hook = true,
            "--help" | "-h" => a.help = true,
            "--version" | "-V" => a.what = "version".into(),
            n => return Err(wrongly(format!("There's no {}. See excalipanel-cli help.", line(n)))),
        }
    }
    Ok(a)
}

/// Does what the arguments say.
pub fn run(args: &[String], around: &Around) -> Said {
    let key = (around.env)("EXCALIPANEL_KEY").unwrap_or_default().trim().to_string();
    let mut out = String::new();
    // whatever goes wrong with this one, nobody is kept from working by it
    let guards = args.iter().find(|a| !a.starts_with('-')).is_some_and(|a| a == "guard");
    let done = read_args(args).map_err(|e| if guards { Stop(0, e.1) } else { e }).and_then(|a| act(&a, around, &key, &mut out));
    let clean = |s: &str| if key.len() < 8 { s.to_string() } else { s.replace(&key, "(the key)") };
    let (code, err) = match done {
        Ok(n) => (n, String::new()),
        Err(Stop(n, e)) => (n, clean(&told::text(&if guards { e } else { format!("Error: {e}") }))),
    };
    Said { out: clean(&out), err, code }
}

/// Writes something where it's to go.
fn put(a: &Ask, around: &Around, text: &str, out: &mut String) -> Result<()> {
    match &a.output {
        Some(f) if f != "-" => {
            let p = around.here.join(f);
            std::fs::write(&p, text).map_err(|e| bad_file(format!("{} can't be written: {e}.", line(f))))?;
        }
        _ => *out += text,
    }
    Ok(())
}

fn json_text(v: &Value) -> String {
    format!("{v:#}\n")
}

fn act(a: &Ask, around: &Around, key: &str, out: &mut String) -> Result<u8> {
    let ink = Ink(around.color && !a.json && a.output.is_none());
    if a.help || a.what == "help" || a.what.is_empty() {
        let of = if a.what == "help" { a.of.first() } else { Some(&a.what).filter(|w| !w.is_empty()) };
        *out += match of {
            Some(w) => more(w).ok_or_else(|| wrongly(format!("There's no {}. See excalipanel-cli help.", line(w))))?,
            None => HELP,
        };
        return if a.what.is_empty() && !a.help { Err(wrongly("It has to say what to do.")) } else { Ok(0) };
    }
    if a.what == "version" {
        *out += &format!("excalipanel-cli {}\n", env!("CARGO_PKG_VERSION"));
        return Ok(0);
    }
    if more(&a.what).is_none() {
        return Err(wrongly(format!("There's no {}. See excalipanel-cli help.", line(&a.what))));
    }
    if a.draft.is_some() && !a.server {
        return Err(if a.what == "guard" { Stop(0, "Only a server has proposals.".into()) } else { wrongly("Only a server has proposals to choose with --draft.") });
    }
    if matches!(a.what.as_str(), "diff" | "apply") {
        return change(a, around, key, &ink, out);
    }
    if a.what == "runs" && a.of.first().is_some_and(|w| w == "push") {
        return runs::push(a, around, key, out);
    }
    match a.what.as_str() {
        "session" => return work::session(a, around, key, &ink, out),
        "remember" => return work::remember(a, around, key, &ink, out),
        "recall" => return work::recall(a, around, key, &ink, out),
        "brief" => return work::brief(a, around, key, out),
        "guard" => return work::guard(a, around, key, &ink, out),
        _ => {}
    }
    // how it was called comes first, as the model may be far away
    let of = match a.what.as_str() {
        "search" => Some("words to look for"),
        "show" | "needs" => Some("a name"),
        "belongs" => Some("a file or a folder"),
        "why" => Some("a file"),
        "page" => Some("a name or a file"),
        _ => None,
    };
    if let Some(of) = of {
        words(a, of)?;
    }
    let l = load::load(a, around, key)?;
    let (m, g) = (&l.project.model, Graph::new(&l.project.model));
    match a.what.as_str() {
        "search" => find(a, &l.project, &g, &ink, out),
        "show" => {
            let id = named(m, &words(a, "a name")?)?;
            show(a, &l.project, &g, &id, &ink, out);
            Ok(0)
        }
        "needs" => {
            let id = named(m, &words(a, "a name")?)?;
            needs(a, m, &g, &id, &ink, out);
            Ok(0)
        }
        "belongs" => belongs(a, around, m, &ink, out),
        "why" => why(a, around, &l, &g, &ink, out),
        "page" => {
            let s = words(a, "a name or a file")?;
            let id = match named(m, &s) {
                Ok(id) => id,
                // a file has what it's of
                Err(e) => {
                    let of = load::place(a, around, m).ok().and_then(|p| Some((p.repository.clone()?, inside(&p.folder, around, &s)?)));
                    let of = of.and_then(|(r, f)| code::Owners::new(m).of(&r, &typed(&f)?.0, None).into_iter().next());
                    of.ok_or(e)?
                }
            };
            let page = brief::page(&l.project, &g, &id, &Default::default()).ok_or_else(|| wrongly("There's nothing to tell of that."))?;
            let noted = excalidraw_rs::architecture::memory::page_of(m, &g, &l.project.memories, &id, excalidraw_rs::model::now_ms());
            let page = noted.map_or(page.clone(), |n| format!("{page}\n{n}"));
            let page = if a.json { json_text(&json!({ "object": id, "page": page })) } else { page };
            // it has texts of the model in it, and is often read at a terminal
            put(a, around, &if a.output.is_none() { told::text(&page) } else { page }, out)?;
            Ok(0)
        }
        "check" => check::check(a, around, &l, &g, &ink, out),
        "runs" => runs::compare(a, around, &l.project, &ink, out),
        "codeowners" => owners(a, around, m, out),
        "export" => export(a, around, &l, &g, out),
        _ => unreachable!("it was looked up"),
    }
}

fn words(a: &Ask, what: &str) -> Result<String> {
    if a.of.is_empty() { Err(wrongly(format!("{} needs {what}. See excalipanel-cli help {0}.", a.what))) } else { Ok(a.of.join(" ")) }
}

/// The object that somebody means by a name, by its id, or by the end of its path.
fn named(m: &Model, s: &str) -> Result<Id> {
    use excalidraw_rs::architecture::hand::{Found, names_of};
    if m.objects.get(s).is_some_and(|o| o.kind != ObjectKind::Root) {
        return Ok(s.into());
    }
    let n = names_of(m);
    let list = |l: Vec<String>| l.iter().map(|x| format!("\n  {}", line(x))).collect::<String>();
    match n.object(s, None) {
        Found::One(id) => Ok(id),
        Found::Several(l) => Err(wrongly(format!("“{}” could be several:{}\nWrite which one.", line(s), list(l)))),
        Found::None => {
            let g = Graph::new(m);
            let p = Project { model: m.clone(), ..Project::empty("", "") };
            let near: Vec<String> = search::search(&p, m, &g, s, None).iter().filter(|h| h.record().0 == Kind::Object).take(5).map(|h| m.path_of(h.record().1)).collect();
            let near = if near.is_empty() { String::new() } else { format!(" There's:{}", list(near)) };
            Err(wrongly(format!("There's nothing called “{}” in the model.{near}", line(s))))
        }
    }
}

fn find(a: &Ask, p: &Project, g: &Graph, ink: &Ink, out: &mut String) -> Result<u8> {
    let text = words(a, "words to look for")?;
    let all = tools::found(p, g, &text);
    let most = a.most.unwrap_or(20);
    if a.json {
        let rows: Vec<Value> = all.iter().take(most).map(|(k, id)| { let mut v = tools::row(&p.model, *k, id); v["kind"] = json!(tools::word_of(*k)); v }).collect();
        *out += &json_text(&json!({ "total": all.len(), "records": rows }));
        return Ok(0);
    }
    if all.is_empty() {
        *out += &format!("Nothing fits “{}”.\n", line(&text));
        return Ok(0);
    }
    for (k, id) in all.iter().take(most) {
        let (name, more) = match k {
            Kind::Object => {
                let o = &p.model.objects[id];
                (p.model.path_of(id), [o.caption.clone(), brief::owner_names(&p.model, o).join(", ")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · "))
            }
            k => (p.model.name_of(*k, id), String::new()),
        };
        let kind = p.model.objects.get(id).map_or(tools::word_of(*k), |o| o.kind.word());
        *out += &format!("{:<11} {}{}\n", kind, ink.strong(&line(&name)), if more.is_empty() { String::new() } else { format!("  {}", ink.weak(&line(&more))) });
    }
    if all.len() > most {
        *out += &ink.weak(&format!("and {} more. --most {} shows them\n", all.len() - most, all.len()));
    }
    Ok(0)
}

fn show(a: &Ask, p: &Project, g: &Graph, id: &str, ink: &Ink, out: &mut String) {
    let m = &p.model;
    if a.json {
        *out += &json_text(&tools::detail(m, g, Kind::Object, id).unwrap_or_default());
        return;
    }
    let o = &m.objects[id];
    let sub = o.subtype.map(|s| format!(", {}", s.name().to_lowercase())).unwrap_or_default();
    *out += &format!("{}\n", ink.strong(&line(&m.path_of(id))));
    let status = if o.status == Status::Live { String::new() } else { format!(", {}", json!(o.status).as_str().unwrap_or_default()) };
    let mut row = |k: &str, v: String| if !v.trim().is_empty() { *out += &format!("  {:<12} {}\n", ink.weak(k), v) };
    row("kind", format!("{}{sub}{status}{}", o.kind.word(), if o.external { ", external" } else { "" }));
    row("id", line(&o.id));
    row("caption", line(&o.caption));
    row("owner", line(&brief::owner_names(m, o).join(", ")));
    row("made with", line(&o.technologies.iter().map(|t| m.name_of(Kind::Technology, t)).collect::<Vec<_>>().join(", ")));
    row("tags", line(&o.tags.iter().map(|t| m.name_of(Kind::Tag, t)).collect::<Vec<_>>().join(", ")));
    for (p, _) in code::places_of(m, o) {
        row("code", line(&format!("{} {}", m.landscape.code.repositories.get(&p.repository).map_or("", |r| &r.name), p.told())));
    }
    for l in &o.links {
        row("link", line(&format!("{} {}", l.name, l.url)));
    }
    let inside: Vec<String> = g.children(id).iter().map(|c| m.name_of(Kind::Object, c)).collect();
    row("in it", line(&inside.join(", ")));
    for d in brief::decisions(m, &[id.to_string()]).iter().filter_map(|d| m.decisions.get(d)) {
        row("decided", line(&format!("{}. {} ({})", d.number, d.title, json!(d.status).as_str().unwrap_or_default())));
    }
    if !o.description.trim().is_empty() {
        *out += &format!("\n{}\n", told::text(o.description.trim()));
    }
}

fn needs(a: &Ask, m: &Model, g: &Graph, id: &str, ink: &Ink, out: &mut String) {
    let most = a.steps.unwrap_or(3).max(1);
    let (needs, needed) = (brief::reached(m, g, id, true, most), brief::reached(m, g, id, false, most));
    if a.json {
        let all = |l: &[brief::Reached]| l.iter().map(|r| json!({ "id": r.object, "path": r.path, "steps": r.steps, "owners": r.owners })).collect::<Vec<_>>();
        *out += &json_text(&json!({ "object": brief::row(m, id), "needs": all(&needs), "neededBy": all(&needed) }));
        return;
    }
    let name = line(&m.path_of(id));
    for (title, l) in [(format!("{name} needs"), &needs), (format!("needs {name}"), &needed)] {
        *out += &format!("{}\n", ink.strong(&title));
        if l.is_empty() {
            *out += "  nothing\n";
        }
        for r in l {
            *out += &format!("  {} {}{}\n", ink.weak(&format!("{:>2}", r.steps)), line(&r.path), if r.owners.is_empty() { String::new() } else { format!("  {}", ink.weak(&line(&r.owners.join(", ")))) });
        }
        out.push('\n');
    }
    // whoever has to be told if it changes
    let mut who: Vec<&String> = needed.iter().flat_map(|r| &r.owners).collect();
    who.sort();
    who.dedup();
    if !who.is_empty() {
        *out += &format!("To be told if it changes: {}\n", line(&who.into_iter().cloned().collect::<Vec<_>>().join(", ")));
    }
}

/// A file as it's called from the top of the repository on, wherever somebody stands.
fn inside(folder: &Path, around: &Around, s: &str) -> Option<String> {
    let (path, at) = match s.rsplit_once(':').filter(|(_, l)| !l.is_empty() && l.bytes().all(|b| b.is_ascii_digit())) {
        Some((p, l)) => (p, format!(":{l}")),
        None => (s, String::new()),
    };
    let top = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.into());
    let full = std::fs::canonicalize(around.here.join(path)).ok();
    match full.as_ref().and_then(|f| f.strip_prefix(&top).ok()) {
        Some(p) => Some(format!("{}{at}", tidy(&p.to_string_lossy())?)),
        // it can be gone, or somebody means it from the top
        None => Some(format!("{}{at}", tidy(path)?)),
    }
}

/// Files that were named, with those that come in for a `-`.
fn files_of(l: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = vec![];
    for f in l {
        if f == "-" {
            let mut s = String::new();
            std::io::Read::read_to_string(&mut std::io::Read::take(std::io::stdin(), 32 << 20), &mut s).map_err(|_| bad_file("What comes in isn't text."))?;
            out.extend(s.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from));
        } else {
            out.push(f.clone());
        }
    }
    Ok(out.into_iter().map(|f| unquoted(&f).unwrap_or(f)).collect())
}

/// A name that Git wrote in quotes, as it does with all that has more than plain letters in it: `"pr\303\274fung.ts"`.
fn unquoted(s: &str) -> Option<String> {
    let mut rest = s.strip_prefix('"')?.strip_suffix('"')?.bytes().peekable();
    let mut out = vec![];
    while let Some(b) = rest.next() {
        if b != b'\\' {
            out.push(b);
            continue;
        }
        let digit = |b: u8| (b'0'..=b'7').contains(&b).then(|| u32::from(b - b'0'));
        out.push(match rest.next()? {
            b @ (b'"' | b'\\') => b,
            b'a' => 7,
            b'b' => 8,
            b't' => b'\t',
            b'n' => b'\n',
            b'v' => 11,
            b'f' => 12,
            b'r' => b'\r',
            b => u8::try_from(digit(b)? * 64 + digit(rest.next()?)? * 8 + digit(rest.next()?)?).ok()?,
        });
    }
    String::from_utf8(out).ok()
}

fn belongs(a: &Ask, around: &Around, m: &Model, ink: &Ink, out: &mut String) -> Result<u8> {
    words(a, "a file or a folder")?;
    let p = load::place(a, around, m)?;
    let r = p.known(m)?;
    let owners = code::Owners::new(m);
    let mut rows = vec![];
    for f in files_of(&a.of)? {
        let Some((path, line_)) = inside(&p.folder, around, &f).and_then(|f| typed(&f)) else { return Err(wrongly(format!("{} isn't in {}.", line(&f), p.folder.display()))) };
        rows.push((path.clone(), owners.of(&r, &path, line_)));
    }
    if a.json {
        *out += &json_text(&rows.iter().map(|(f, l)| json!({ "path": f, "objects": l.iter().map(|o| brief::row(m, o)).collect::<Vec<_>>() })).collect());
        return Ok(0);
    }
    let wide = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0).min(60);
    for (f, l) in rows {
        let told: Vec<String> = l.iter().filter_map(|o| m.objects.get(o)).map(|o| { let w = brief::owner_names(m, o); format!("{}{}", line(&m.path_of(&o.id)), if w.is_empty() { String::new() } else { format!("  {}", ink.weak(&line(&w.join(", ")))) }) }).collect();
        *out += &format!("{:<wide$}  {}\n", line(&f), if told.is_empty() { ink.weak("nothing in the model") } else { told.join("; ") });
    }
    Ok(0)
}

fn why(a: &Ask, around: &Around, l: &Loaded, g: &Graph, ink: &Ink, out: &mut String) -> Result<u8> {
    let s = words(a, "a file")?;
    let m = &l.project.model;
    let p = load::place(a, around, m)?;
    let r = p.known(m)?;
    let (path, at) = inside(&p.folder, around, &s).and_then(|f| typed(&f)).ok_or_else(|| wrongly(format!("{} isn't in {}.", line(&s), p.folder.display())))?;
    let w = brief::why(&l.project, g, &r, &path, at);
    if a.json {
        *out += &json_text(&json!({
            "path": path, "line": at, "by": w.by, "objects": w.objects.iter().map(|o| brief::row(m, o)).collect::<Vec<_>>(), "owners": w.owners,
            "decisions": w.decisions.iter().map(|d| tools::row(m, Kind::Decision, d)).collect::<Vec<_>>(),
            "rules": w.rules.iter().filter_map(|r| Some((r, m.landscape.rules.get(r)?))).map(|(id, r)| json!({ "id": id, "name": r.name, "why": r.why, "severity": r.severity })).collect::<Vec<_>>(),
            "versions": w.versions.iter().map(|(n, t, what)| json!({ "name": n, "time": t, "what": what })).collect::<Vec<_>>(),
        }));
        return Ok(0);
    }
    *out += &format!("{}\n", ink.strong(&format!("{}{}", line(&path), at.map(|n| format!(":{n}")).unwrap_or_default())));
    if w.objects.is_empty() {
        *out += "  Nothing in the model says that it's here.\n";
    }
    for o in &w.objects {
        let x = &m.objects[o];
        *out += &format!("  {}{}\n", line(&m.path_of(o)), if x.caption.is_empty() { String::new() } else { format!("  {}", ink.weak(&line(&x.caption))) });
    }
    if !w.objects.is_empty() {
        *out += &ink.weak(&format!("  as {} says\n", if w.by.is_empty() { "the whole repository".into() } else { line(&w.by) }));
    }
    let mut part = |title: &str, l: Vec<String>| if !l.is_empty() {
        *out += &format!("\n{}\n", ink.strong(title));
        l.iter().for_each(|x| *out += &format!("  {x}\n"));
    };
    part("Owned by", w.owners.iter().map(|o| line(o)).collect());
    part("Decided", w.decisions.iter().filter_map(|d| m.decisions.get(d)).take(10).map(|d| line(&format!("{}. {} ({}){}", d.number, d.title, json!(d.status).as_str().unwrap_or_default(), if d.summary.is_empty() { String::new() } else { format!(": {}", d.summary) }))).collect());
    part("Rules", w.rules.iter().filter_map(|r| m.landscape.rules.get(r)).take(20).map(|r| line(&format!("{}{}", r.name, if r.why.is_empty() { String::new() } else { format!(". {}", r.why) }))).collect());
    part("Changed in the model", w.versions.iter().map(|(n, t, what)| line(&format!("{} {what} in “{n}”", if *t == 0 { "          ".into() } else { told::day(*t) }))).collect());
    Ok(0)
}

// ------------------------------------------------------------------------------ CODEOWNERS

/// Whether a file isn't where its name says, or only by a link.
fn leads_out(folder: &Path, path: &Path) -> bool {
    let Ok(way) = path.strip_prefix(folder) else { return true };
    way.ancestors().filter(|w| !w.as_os_str().is_empty()).any(|w| std::fs::symlink_metadata(folder.join(w)).is_ok_and(|m| m.file_type().is_symlink()))
}

const USUAL: [&str; 4] = [".github/CODEOWNERS", "CODEOWNERS", "docs/CODEOWNERS", ".gitlab/CODEOWNERS"];

fn owners(a: &Ask, around: &Around, m: &Model, out: &mut String) -> Result<u8> {
    let p = load::place(a, around, m)?;
    let made = codeowners(m, &p.known(m)?, &a.organization);
    let path = match &a.file {
        Some(f) => around.here.join(f),
        None => USUAL.iter().map(|u| p.folder.join(u)).find(|u| u.is_file()).unwrap_or_else(|| p.folder.join(USUAL[0])),
    };
    let told = |l: &[Id]| l.iter().take(20).map(|o| format!("#   {}\n", line(&m.path_of(o)))).collect::<String>() + &if l.len() > 20 { format!("#   and {} more\n", l.len() - 20) } else { String::new() };
    let mut more = String::new();
    if !made.without_place.is_empty() {
        more += &format!("# These have an owner and don't say where they are:\n{}", told(&made.without_place));
    }
    if !made.without_owner.is_empty() {
        more += &format!("# These are in the code and nobody owns them:\n{}", told(&made.without_owner));
    }
    if a.json {
        *out += &json_text(&json!({ "block": made.block, "file": path.display().to_string(), "withoutPlace": made.without_place, "withoutOwner": made.without_owner }));
        if !a.write && !a.check {
            return Ok(0);
        }
    }
    let now = if path.is_file() { std::fs::read_to_string(&path).map_err(|e| bad_file(format!("{} can't be read: {e}.", path.display())))? } else { String::new() };
    let then = with_block(&now, &made.block);
    // the repository can be somebody else's, and a link in it can lead anywhere
    if a.write && a.file.is_none() && leads_out(&p.folder, &path) {
        return Err(bad_file(format!("{} is a link, or is in one, so it isn't written. Say with --file where it's to go.", path.display())));
    }
    match (a.write, a.check) {
        (true, true) => Err(wrongly("It's either --write or --check.")),
        (_, true) if now == then => {
            *out += if a.json { "" } else { "CODEOWNERS is as the model says.\n" };
            Ok(0)
        }
        (_, true) => Err(Stop(FOUND, format!("{} isn't as the model says. excalipanel-cli codeowners --write mends it.", path.display()))),
        (true, _) if now == then => {
            *out += if a.json { "" } else { "CODEOWNERS is as the model says already.\n" };
            Ok(0)
        }
        (true, _) => {
            if let Some(d) = path.parent() {
                std::fs::create_dir_all(d).map_err(|e| bad_file(format!("{} can't be made: {e}.", d.display())))?;
            }
            excalidraw_rs::app::write_file(&path, then.as_bytes()).map_err(|e| bad_file(format!("{} can't be written: {e}.", path.display())))?;
            *out += &if a.json { String::new() } else { format!("{} was written.\n{more}", path.display()) };
            Ok(0)
        }
        _ => {
            *out += &told::text(&made.block);
            *out += &more;
            Ok(0)
        }
    }
}

// ---------------------------------------------------------------------------------- files

fn export(a: &Ask, around: &Around, l: &Loaded, g: &Graph, out: &mut String) -> Result<u8> {
    let (m, redact) = (&l.project.model, !a.private);
    let form = a.form.as_deref().unwrap_or(if a.json { "json" } else { "yaml" });
    let mut left: Vec<(String, usize)> = vec![];
    let text = match form {
        "yaml" | "by-hand" => {
            let w = excalidraw_rs::architecture::hand::write(m, Ways { ids: a.ids, without_places: false, redact });
            left = w.omitted.into_iter().map(|(a, b)| (a.to_string(), b)).collect();
            w.text
        }
        "structurizr" | "dsl" => {
            let (t, l) = foreign::structurizr(m, g, redact);
            left = l.into_iter().map(|(a, b)| (a.to_string(), b)).collect();
            t
        }
        "json" => {
            let e = excalidraw_rs::architecture::Export { model: m, project: &l.project.id, revision: l.project.revision, label: String::new(), scope: excalidraw_rs::architecture::Scope::Landscape, redact, time: excalidraw_rs::model::now_ms() };
            json_text(&serde_json::to_value(e.run()).unwrap_or_default())
        }
        "markdown" | "llms" => {
            let r = report::report(m, g, &excalidraw_rs::architecture::Scope::Landscape, redact).ok_or_else(|| wrongly("There's nothing in the model."))?;
            if form == "llms" { r.llms() } else { r.markdown() }
        }
        "project" => l.project.to_file(),
        f => return Err(wrongly(format!("There's no form {}. See excalipanel-cli help export.", line(f)))),
    };
    put(a, around, &text, out)?;
    // only where it's not in the way of what was asked for
    if a.output.is_some() && !left.is_empty() {
        *out += &format!("Left out, as there's no place for it: {}\n", left.iter().map(|(w, n)| format!("{w} ({n})")).collect::<Vec<_>>().join(", "));
    }
    Ok(0)
}

fn change(a: &Ask, around: &Around, key: &str, ink: &Ink, out: &mut String) -> Result<u8> {
    let [file] = &a.of[..] else { return Err(wrongly(format!("{} needs one file. What belongs to it is found by its include.", a.what))) };
    if a.keep && (a.remove || a.force) {
        return Err(wrongly("It's either --keep or --remove."));
    }
    let gone = if a.force { Gone::Force } else if a.remove { Gone::TakeOut } else { Gone::Keep };
    let path = around.here.join(file);
    if a.server {
        let s = server::Server::from_env(around.env, key)?;
        return s.change(a, &load::packed(&path)?, gone, ink, out);
    }
    let l = load::load(a, around, key)?;
    if a.what == "apply" && !matches!(l.origin, Origin::Project(_)) {
        return Err(wrongly("Only a project (.excalipanel) or a landscape on a server can be changed. Say which with --model or --server."));
    }
    let mut s = Session::new(l.project.clone());
    let i: Import = load::read_into(s.model(), &l.project.id, &path, if a.keep { Known::Keep } else { Known::Update }, gone)?;
    if !i.issues.is_empty() {
        return Err(bad_file(format!("{} can't be read as a model:\n{}", line(file), told::issues(&i.issues, file))));
    }
    let commands = i.finished(s.model(), &mut excalidraw_rs::model::new_id, excalidraw_rs::model::now_ms());
    let set = would(s.model(), &commands, 0).map_err(|e| bad_file(e.message))?;
    let nothing = set.changes.is_empty();
    if a.json {
        *out += &json_text(&told::change_json(s.model(), &commands, &set, &i));
    } else {
        *out += &told::changes(s.model(), &commands, &set, &i, ink);
    }
    if a.what == "diff" {
        return Ok(if a.exit_code && !nothing { FOUND } else { 0 });
    }
    if nothing {
        return Ok(0);
    }
    let Origin::Project(p) = &l.origin else { unreachable!("it was looked at") };
    s.author = (around.env)("EXCALIPANEL_AUTHOR").unwrap_or_default();
    s.run("Apply a model from files", None, commands).map_err(|e| bad_file(e.message))?;
    excalidraw_rs::app::write_file(p, s.text().as_bytes()).map_err(|e| bad_file(format!("{} can't be written: {e}.", p.display())))?;
    if !a.json {
        let n = i.rows.iter().filter(|r| r.action != Action::Keep).count();
        *out += &format!("{} was changed: {n} records.\n", p.display());
    }
    Ok(0)
}

/// Where a repository is that's looked at, and which of the model's it is.
pub(crate) struct Place {
    pub folder: PathBuf,
    pub repository: Option<Id>,
}

impl Place {
    /// The one of the model, or why it isn't known.
    fn known(&self, m: &Model) -> Result<Id> {
        self.repository.clone().ok_or_else(|| {
            let all: Vec<String> = m.landscape.code.repositories.values().map(|r| line(&r.name)).collect();
            wrongly(if all.is_empty() { "Nothing in the model says where it is in the code yet. In the app that's said at each object, and in files with `at`.".into() } else { format!("Which repository of the model is {}? Say it with --repository: {}.", self.folder.display(), all.join(", ")) })
        })
    }
}

//! What runs in a cluster: held against the model, or told to a server. It's read from what `kubectl` wrote, or inside of a cluster from the cluster itself
//! with what a pod may see there. It's only ever looked at. Names, images and counts are all that's taken, before anything is sent.

use super::server::Server;
use super::told::{Ink, line};
use super::{AWAY, Around, Ask, FOUND, Result, Stop, bad_file, json_text, wrongly};
use excalidraw_rs::architecture::delivery::find_environment;
use excalidraw_rs::architecture::runs::{self, Difference, Found, KINDS, Look, MOST_BYTES, Reader, SeenBy, Standing, against};
use excalidraw_rs::architecture::{Kind, Model, Project};
use serde_json::{Map, Value, json};
use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

/// Where a pod finds who it is.
const ACCOUNT: &str = "/var/run/secrets/kubernetes.io/serviceaccount";
const PAGES: usize = 20;

fn read(a: &Ask, around: &Around, files: &[String]) -> Result<(Found, SeenBy)> {
    if a.in_cluster {
        if !files.is_empty() {
            return Err(wrongly("It's either a file or --in-cluster."));
        }
        return Ok((cluster(around, &a.namespaces)?, SeenBy::Told));
    }
    let mut r = Reader::new(&a.namespaces);
    let from_outside = [String::from("-")];
    for f in if files.is_empty() { &from_outside[..] } else { files } {
        let mut text = String::new();
        let most = MOST_BYTES as u64 + 1;
        if f == "-" {
            std::io::stdin().take(most).read_to_string(&mut text).map_err(|e| bad_file(format!("What came in can't be read: {e}.")))?;
        } else {
            std::fs::File::open(around.here.join(f)).and_then(|x| x.take(most).read_to_string(&mut text)).map_err(|e| bad_file(format!("{} can't be read: {e}.", line(f))))?;
        }
        r.text(&text).map_err(|e| bad_file(format!("{}: {e}", line(f))))?;
    }
    let f = r.done();
    let by = if f.is_live { SeenBy::File } else { SeenBy::Manifests };
    Ok((f, by))
}

/// Asks the cluster that this runs in, as the account of its pod.
fn cluster(around: &Around, namespaces: &[String]) -> Result<Found> {
    let get = |n: &str| (around.env)(n).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    let away = |s: String| Stop(AWAY, s);
    let folder = PathBuf::from(get("EXCALIPANEL_SERVICE_ACCOUNT").unwrap_or(ACCOUNT.into()));
    let file = |n: &str| std::fs::read(folder.join(n)).map_err(|e| wrongly(format!("{} can't be read: {e}. --in-cluster only works in a pod that has an account.", folder.join(n).display())));
    let token = String::from_utf8_lossy(&file("token")?).trim().to_string();
    let address = match (get("EXCALIPANEL_CLUSTER"), get("KUBERNETES_SERVICE_HOST")) {
        // for trying it out, and then only on this computer without encryption
        (Some(a), _) if a.starts_with("https://") || excalidraw_rs::ai::is_here(&a) => a.trim_end_matches('/').to_string(),
        (None, Some(h)) => {
            let h = if h.contains(':') && !h.starts_with('[') { format!("[{h}]") } else { h };
            format!("https://{h}:{}", get("KUBERNETES_SERVICE_PORT_HTTPS").or_else(|| get("KUBERNETES_SERVICE_PORT")).unwrap_or("443".into()))
        }
        _ => return Err(wrongly("KUBERNETES_SERVICE_HOST isn't set. --in-cluster only works in a pod.")),
    };
    let c = ureq::Agent::config_builder().http_status_as_error(false).max_redirects(0).proxy(None).timeout_connect(Some(Duration::from_secs(10))).timeout_global(Some(Duration::from_secs(60)));
    let c = if address.starts_with("https://") {
        let pem = file("ca.crt")?;
        let all: Vec<ureq::tls::Certificate<'static>> = ureq::tls::parse_pem(&pem).filter_map(|i| match i {
            Ok(ureq::tls::PemItem::Certificate(c)) => Some(c.to_owned()),
            _ => None,
        }).collect();
        let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::new_with_certs(&all));
        #[cfg(windows)]
        let tls = tls.provider(ureq::tls::TlsProvider::NativeTls);
        c.tls_config(tls.build())
    } else {
        c
    };
    let agent: ureq::Agent = c.build().into();
    let mut r = Reader::new(namespaces);
    let within: Vec<Option<&str>> = if namespaces.is_empty() { vec![None] } else { namespaces.iter().map(|n| Some(n.as_str())).collect() };
    let mut read = 0;
    for kind in KINDS {
        for n in &within {
            let mut more = String::new();
            for page in 0.. {
                let next = if more.is_empty() { String::new() } else { format!("&continue={}", escaped(&more)) };
                let mut x = agent.get(format!("{address}{}?limit=500{next}", kind.path(*n))).header("authorization", format!("Bearer {token}")).header("accept", "application/json").call().map_err(|e| away(format!("The cluster can't be asked: {}.", line(&e.to_string()))))?;
                match x.status().as_u16() {
                    200 => {}
                    // it's told of what may be seen
                    403 | 404 => break,
                    401 => return Err(Stop(super::REFUSED, "The cluster doesn't know the account of this pod.".into())),
                    s => return Err(away(format!("The cluster answered with {s}."))),
                }
                read += 1;
                let text = x.body_mut().with_config().limit(MOST_BYTES as u64).read_to_string().map_err(|e| away(format!("What the cluster answered can't be read: {}.", line(&e.to_string()))))?;
                more = r.json(&text).map_err(|e| away(format!("What the cluster answered can't be read: {e}")))?.unwrap_or_default();
                if more.is_empty() || page + 1 >= PAGES {
                    break;
                }
            }
        }
    }
    if read == 0 {
        return Err(Stop(super::REFUSED, "The account of this pod may read none of what runs. The example has the rights that it needs.".into()));
    }
    Ok(r.done())
}

fn escaped(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Tells a server what was found.
pub fn push(a: &Ask, around: &Around, key: &str, out: &mut String) -> Result<u8> {
    let environment = a.environment.as_ref().ok_or_else(|| wrongly("Say which environment it is with --environment."))?;
    let cluster = a.cluster.clone().unwrap_or("Kubernetes".into());
    let s = Server::from_env(around.env, key)?;
    let (f, by) = read(a, around, &a.of[1..])?;
    let n = f.things.len();
    let v = s.tell_runs(&json!({ "environment": environment, "cluster": cluster, "things": f.things, "more": f.more, "by": by }))?;
    *out += &if a.json { json_text(&json!({ "told": n, "more": f.more, "time": v["time"] })) } else { format!("Told what runs in {}: {n} things{}\n", line(&cluster), if f.more { ", and there were more than are kept" } else { "" }) };
    Ok(0)
}

fn word(s: Standing) -> &'static str {
    match s {
        Standing::Different => "different",
        Standing::OnlyRuns => "only runs",
        Standing::OnlyModel => "only in model",
        Standing::Known => "as in model",
        Standing::LeftOut => "left out",
    }
}

fn told(d: &Difference) -> String {
    match d {
        Difference::NoInstance => "no instance in the model".into(),
        Difference::Count { model, runs } => format!("{runs} are to run, and the model says {model}"),
        Difference::Version { released, runs } => format!("{} runs, and the last release was {}", line(runs), line(released)),
    }
}

/// Holds what was found against the model.
pub fn compare(a: &Ask, around: &Around, p: &Project, ink: &Ink, out: &mut String) -> Result<u8> {
    let m: &Model = &p.model;
    let e = match &a.environment {
        Some(e) => find_environment(m, e).map_err(wrongly)?.id,
        None => match &m.environments_in_order()[..] {
            [one] => one.id.clone(),
            _ => return Err(wrongly("Say which environment it is with --environment.")),
        },
    };
    let (f, by) = read(a, around, &a.of)?;
    let look = Look { id: "now".into(), environment: e.clone(), cluster: a.cluster.clone().unwrap_or("Kubernetes".into()), by, time: 0, things: f.things, more: f.more, extra: Map::new() };
    let x = against(m, &e, &[look], &p.releases);
    let odd = x.rows.iter().filter(|r| matches!(r.standing, Standing::Different | Standing::OnlyRuns | Standing::OnlyModel)).count();
    let code = if a.exit_code && odd > 0 { FOUND } else { 0 };
    if a.json {
        let mut v = serde_json::json!(runs::told(m, &e, &x));
        // it was looked at now, which whoever asks knows
        v["time"] = Value::Null;
        *out += &json_text(&v);
        return Ok(code);
    }
    *out += &format!("{}\n", ink.strong(&line(&m.name_of(Kind::Environment, &e))));
    for r in x.rows.iter().filter(|r| a.all || r.standing != Standing::LeftOut) {
        let keys: Vec<String> = r.things.iter().map(|i| x.things[*i].key()).collect();
        let name = r.object.as_ref().map(|o| m.path_of(o)).unwrap_or_else(|| keys.join(", "));
        let w = format!("{:<14}", word(r.standing));
        let w = match r.standing {
            Standing::Known => ink.good(&w),
            Standing::LeftOut => ink.weak(&w),
            _ => ink.fair(&w),
        };
        let more: Vec<String> = r.ready.map(|n| format!("{}/{}", n.0, n.1)).into_iter().chain(r.version.as_ref().map(|v| line(v))).chain(r.differences.iter().map(told)).chain(r.left.as_ref().map(|l| line(l))).collect();
        *out += &format!("  {w} {}{}\n", line(&name), if more.is_empty() { String::new() } else { format!("  {}", ink.weak(&more.join(", "))) });
    }
    if x.more {
        *out += "There was more than is looked at. Name the namespaces that matter.\n";
    }
    *out += &format!("{} as in the model, {odd} not\n", x.count(Standing::Known));
    Ok(code)
}

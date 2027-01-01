//! Asking `kubectl` on this computer. It's only ever run because somebody pressed a button, without a shell, and only for what it knows of clusters
//! (`config`) and for what's there (`get`). What it asks with, and where, is up to its own settings. It changes nothing.

use crate::architecture::runs::{Found, KINDS, MOST_BYTES, Reader};
use crate::lang::{fill, t};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const LONGEST: Duration = Duration::from_secs(60);

/// Where it is. Only folders that programs are in by their whole path are looked at, so not the one that a project was opened from.
pub fn find() -> Option<PathBuf> {
    let name = if cfg!(windows) { "kubectl.exe" } else { "kubectl" };
    std::env::split_paths(&std::env::var_os("PATH")?).filter(|d| d.is_absolute()).map(|d| d.join(name)).find(|p| p.is_file())
}

/// A name of a context or a namespace, as far as one can be one. None begins like an option, whatever it's written behind.
fn fine(s: &str) -> bool {
    !s.is_empty() && s.len() <= 400 && !s.starts_with('-') && !s.chars().any(|c| c.is_control() || c.is_whitespace())
}

/// Runs it and gives what it wrote. It's ended if that takes too long or is too much.
fn run(at: &Path, args: &[String], most: usize) -> Result<Vec<u8>, String> {
    let mut c = Command::new(at);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    let mut child = c.spawn().map_err(|e| fill("arch.k_not_run", "kubectl can't be run: {why}", &[("why", &e.to_string())]))?;
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let read = |r: Option<Box<dyn Read + Send>>, most: usize| std::thread::spawn(move || {
        let mut b = vec![];
        if let Some(r) = r {
            let _ = r.take(most as u64 + 1).read_to_end(&mut b);
        }
        b
    });
    let out = read(out.map(|r| Box::new(r) as _), most);
    let err = read(err.map(|r| Box::new(r) as _), 4000);
    let until = Instant::now() + LONGEST;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if Instant::now() > until => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => break None,
        }
    };
    // another program that it starts can still hold on to what it wrote to, so that isn't waited for then
    let Some(status) = status else { return Err(t("arch.k_too_slow", "kubectl took too long").into()) };
    let out = out.join().unwrap_or_default();
    if out.len() > most {
        return Err(t("arch.k_too_much", "It wrote more than can be looked at. Name the namespaces that matter").into());
    }
    if status.success() {
        return Ok(out);
    }
    let said: String = String::from_utf8_lossy(&err.join().unwrap_or_default()).lines().filter(|l| !l.trim().is_empty()).take(3).collect::<Vec<_>>().join(" ").chars().filter(|c| !crate::architecture::runs::is_odd(*c)).take(300).collect();
    Err(fill("arch.k_said", "kubectl says: {what}", &[("what", if said.is_empty() { "…" } else { &said })]))
}

/// The contexts that it knows, and the one that it uses by itself.
pub fn contexts(at: &Path) -> Result<(Vec<String>, Option<String>), String> {
    let words = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let all = run(at, &words(&["config", "get-contexts", "-o", "name"]), 1 << 20)?;
    let all: Vec<String> = String::from_utf8_lossy(&all).lines().map(str::trim).filter(|l| fine(l)).take(500).map(Into::into).collect();
    // it's an error for it if there's none
    let now = run(at, &words(&["config", "current-context"]), 4000).ok().map(|b| String::from_utf8_lossy(&b).trim().to_string()).filter(|n| all.contains(n));
    Ok((all, now))
}

/// What it's asked with for what's there.
pub fn question(context: &str, namespace: Option<&str>) -> Vec<String> {
    let kinds = KINDS.map(|k| format!("{}s", k.word().to_lowercase()).replace("ingresss", "ingresses")).join(",");
    let space = match namespace {
        Some(n) => format!("--namespace={n}"),
        None => "--all-namespaces".into(),
    };
    vec!["get".into(), kinds, format!("--context={context}"), space, "--output=json".into(), "--ignore-not-found=true".into(), "--request-timeout=20s".into()]
}

/// What's there by a context, in some namespaces or in all but those of the cluster itself.
pub fn look(at: &Path, context: &str, namespaces: &[String]) -> Result<Found, String> {
    if !fine(context) || !namespaces.iter().all(|n| fine(n)) {
        return Err(t("arch.k_odd_name", "That can't be the name of a context or a namespace").into());
    }
    let mut r = Reader::new(namespaces);
    let within: Vec<Option<&str>> = if namespaces.is_empty() { vec![None] } else { namespaces.iter().map(|n| Some(n.as_str())).collect() };
    for n in within {
        let b = run(at, &question(context, n), MOST_BYTES)?;
        let text = String::from_utf8(b).map_err(|_| t("arch.k_unreadable", "What kubectl wrote can't be read").to_string())?;
        // it writes nothing if there's nothing
        if !text.trim().is_empty() {
            r.json(&text)?;
        }
    }
    Ok(r.done())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn program(name: &str, text: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("excalipanel-kubectl-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("kubectl");
        std::fs::write(&p, format!("#!/bin/sh\n{text}")).unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[test]
    fn only_looking_is_asked_of_it() {
        let p = program("asks", "echo \"$@\" >> \"$(dirname \"$0\")/asked\"\ncase \"$1 $2\" in\n'config get-contexts') printf 'home\\n--evil\\nwork\\n' ;;\n'config current-context') echo work ;;\nget*) echo '{\"kind\":\"List\",\"items\":[{\"kind\":\"Deployment\",\"metadata\":{\"name\":\"web\",\"namespace\":\"shop\"},\"spec\":{},\"status\":{}}]}' ;;\nesac\n");
        assert_eq!(contexts(&p).unwrap(), (vec!["home".to_string(), "work".into()], Some("work".into())), "none that would be an option");
        assert_eq!(look(&p, "home; rm -rf", &[]).unwrap_err(), "That can't be the name of a context or a namespace");
        assert_eq!(look(&p, "home$(x)", &["shop".into()]).unwrap().things.len(), 1, "nothing of it is read by a shell");
        let asked = std::fs::read_to_string(p.with_file_name("asked")).unwrap();
        let all: Vec<&str> = asked.lines().collect();
        assert_eq!(all[2], "get deployments,statefulsets,daemonsets,cronjobs,services,ingresses --context=home$(x) --namespace=shop --output=json --ignore-not-found=true --request-timeout=20s");
        assert!(all.iter().all(|l| l.starts_with("get ") || l.starts_with("config ")));
        let bad = program("bad", "echo 'error: You must be logged in to the server' >&2\nexit 1\n");
        assert!(look(&bad, "home", &[]).unwrap_err().contains("logged in"));
        for p in [p, bad] {
            std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
        }
    }
}

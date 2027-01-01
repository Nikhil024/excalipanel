//! What runs, held against a model at the command line, and a cluster that's asked from inside. The cluster is a server of the test's own.

use excalipanel_cli::{Around, Said, run};
use serde_json::Value;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

const SHOP: &str = "\
excalipanel: 1
systems:
  Shop:
    apps:
      Web:
      API:
environments:
  Live:
    nodes:
      Cluster:
        runs: [Web, API]
";

const SEEN: &str = r#"{"kind":"List","items":[
 {"kind":"Deployment","metadata":{"name":"web","namespace":"shop"},"spec":{"replicas":2,"template":{"spec":{"containers":[{"image":"web:1.0","env":[{"name":"T","value":"hunter2"}]}]}}},"status":{"readyReplicas":2}},
 {"kind":"Deployment","metadata":{"name":"mail\u001b[31m","namespace":"shop"},"spec":{},"status":{}}]}"#;

fn folder(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("excalipanel.yaml"), SHOP).unwrap();
    std::fs::write(d.join("seen.json"), SEEN).unwrap();
    d
}

fn cli(d: &Path, env: &dyn Fn(&str) -> Option<String>, args: &[&str]) -> Said {
    run(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>(), &Around { env, here: d, color: false })
}

#[test]
fn what_runs_is_held_against_a_model_in_files() {
    let d = folder("cli-runs");
    let no = |_: &str| None;
    let s = cli(&d, &no, &["runs", "seen.json", "--exit-code"]);
    assert_eq!(s.code, 5, "{}{}", s.out, s.err);
    assert!(s.out.contains("as in model    Shop / Web  2/2, 1.0") && s.out.contains("only in model  Shop / API") && s.out.contains("only runs"), "{}", s.out);
    assert!(!s.out.contains('\u{1b}'), "nothing of a cluster gets to the terminal as it is");
    assert_eq!(cli(&d, &no, &["runs", "seen.json"]).code, 0);
    let v: Value = serde_json::from_str(&cli(&d, &no, &["runs", "seen.json", "--environment", "live", "--json"]).out).unwrap();
    assert_eq!((v["counts"]["known"].as_i64(), v["counts"]["only-model"].as_i64(), v["counts"]["only-runs"].as_i64()), (Some(1), Some(1), Some(1)));
    assert_eq!(cli(&d, &no, &["runs", "seen.json", "--environment", "Nowhere"]).code, 1);
    std::fs::write(d.join("bad.json"), "{").unwrap();
    assert_eq!(cli(&d, &no, &["runs", "bad.json"]).code, 2);
    assert_eq!(cli(&d, &no, &["runs", "push", "seen.json"]).code, 1, "it has to say which environment");
    let s = cli(&d, &no, &["runs", "push", "seen.json", "--environment", "Live"]);
    assert!(s.code == 1 && s.err.contains("EXCALIPANEL_ADDRESS"), "{}", s.err);
}

#[test]
fn a_cluster_is_asked_as_the_account_of_the_pod() {
    let d = folder("cli-cluster");
    std::fs::write(d.join("token"), "from-the-pod\n").unwrap();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    let (send, asked) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let (mut s, mut b, mut n) = (s.unwrap(), [0u8; 4096], 0);
            while !b[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                n += s.read(&mut b[n..]).unwrap();
            }
            let text = String::from_utf8_lossy(&b[..n]).into_owned();
            let path = text.split(' ').nth(1).unwrap().to_string();
            // two pages of one kind, and one kind that it may not see
            let one = |name: &str, more: &str| format!(r#"{{"kind":"DeploymentList","metadata":{{"continue":"{more}"}},"items":[{{"metadata":{{"name":"{name}","namespace":"shop"}},"spec":{{}},"status":{{"readyReplicas":1}}}}]}}"#);
            let (status, body) = match path.as_str() {
                "/apis/apps/v1/namespaces/shop/deployments?limit=500" => ("200 OK", one("web", "a+b=")),
                "/apis/apps/v1/namespaces/shop/deployments?limit=500&continue=a%2Bb%3D" => ("200 OK", one("api", "")),
                p if p.contains("ingresses") => ("403 Forbidden", "{}".into()),
                _ => ("200 OK", r#"{"kind":"XList","items":[]}"#.into()),
            };
            write!(s, "HTTP/1.1 {status}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).unwrap();
            send.send(text).unwrap();
        }
    });
    let folder = d.to_str().unwrap().to_string();
    let env = |n: &str| match n {
        "EXCALIPANEL_SERVICE_ACCOUNT" => Some(folder.clone()),
        "EXCALIPANEL_CLUSTER" => Some(at.clone()),
        _ => None,
    };
    let s = cli(&d, &env, &["runs", "--in-cluster", "--namespace", "shop"]);
    assert_eq!((s.code, s.out.contains("2 as in the model, 0 not")), (0, true), "{}{}", s.out, s.err);
    let all: Vec<String> = asked.try_iter().collect();
    assert!(all.len() == 7 && all.iter().all(|a| a.starts_with("GET ") && a.to_lowercase().contains("authorization: bearer from-the-pod")));
    // never without encryption to anywhere else
    let far = |n: &str| match n {
        "EXCALIPANEL_CLUSTER" => Some("http://cluster.example.com".into()),
        n => env(n),
    };
    assert_eq!(cli(&d, &far, &["runs", "--in-cluster"]).code, 1);
}

#[test]
fn the_examples_may_only_look() {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../service/examples/kubernetes");
    for f in ["runs.yaml", "runs-in-one-namespace.yaml", "token-for-the-server.yaml"] {
        let text = std::fs::read_to_string(at.join(f)).unwrap();
        let verbs: Vec<&str> = text.lines().filter(|l| l.contains("verbs:")).map(str::trim).collect();
        assert!(verbs.len() == 4 && verbs.iter().all(|v| *v == "verbs: [\"get\", \"list\"]"), "{f}: {verbs:?}");
        let resources: Vec<&str> = text.lines().filter(|l| l.contains("resources: [")).map(str::trim).collect();
        assert_eq!(resources, ["resources: [\"deployments\", \"statefulsets\", \"daemonsets\"]", "resources: [\"cronjobs\"]", "resources: [\"services\"]", "resources: [\"ingresses\"]"], "{f}");
        let n = excalidraw_rs::architecture::runs::read(&text, &[]).unwrap().things.len();
        assert_eq!(n, usize::from(f != "token-for-the-server.yaml"), "{f} can be read, and has the job");
    }
}

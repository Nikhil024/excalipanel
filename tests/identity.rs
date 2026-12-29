//! Q01: the fork has a name of its own everywhere, and never touches what belongs to Excalidraw RS.

mod support;

use excalidraw_rs::connect::{Client, Places, link};
use excalidraw_rs::identity::{self, ID, NAME, UPSTREAM, UPSTREAM_ID, UPSTREAM_REPOSITORY};
use excalidraw_rs::update::{State, Updates};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;
use support::*;

fn text(file: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// All files in a folder, with what's in them and when they were written.
fn all(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut out = BTreeMap::new();
    for f in std::fs::read_dir(dir).unwrap().flatten() {
        if f.path().is_dir() {
            out.extend(all(&f.path()));
        } else {
            out.insert(f.path(), (std::fs::read(f.path()).unwrap(), f.metadata().unwrap().modified().unwrap()));
        }
    }
    out
}

/// What somebody has who used Excalidraw RS, with work that it didn't save before a crash.
fn upstream(dir: &Path) -> PathBuf {
    let theirs = dir.join(UPSTREAM_ID);
    let put = |f: &str, s: &str| {
        let f = theirs.join(f);
        std::fs::create_dir_all(f.parent().unwrap()).unwrap();
        std::fs::write(f, s).unwrap();
    };
    let settings = json!({ "dark": true, "skip_first_steps": true, "language": "de-DE", "reopen": ["/a.excalidraw"],
        "ai": { "service": "OpenAi", "keys": { "OpenAi": "locked" } } });
    put("settings.json", &settings.to_string());
    let item = json!({ "id": "one", "status": "unpublished", "name": "Mine", "elements": [
        { "id": "r", "type": "rectangle", "x": 0, "y": 0, "width": 100, "height": 50 }] });
    put("library/personal.excalidrawlib", &json!({ "type": "excalidrawlib", "version": 2, "libraryItems": [item] }).to_string());
    put("library/images/picture", "bytes");
    let drawing = json!({ "type": "excalidraw", "version": 2, "elements": [
        { "id": "r", "type": "rectangle", "x": 0, "y": 0, "width": 100, "height": 50 }] });
    put("recovery/left.excalidraw", &drawing.to_string());
    put("recovery/left.lock", "");
    put("windows/1.json", r#"{"port":1,"key":"theirs"}"#);
    put("running.lock", "");
    theirs
}

/// The settings of the other app are where this one begins, and stay as they are, whatever this one does then.
#[test]
fn both_apps_keep_to_themselves() {
    let dir = folder("side-by-side");
    let theirs = upstream(&dir);
    let before = all(&theirs);
    let ours = dir.join(ID);
    assert!(identity::begin_with(&theirs, &ours));
    assert!(all(&dir).keys().all(|f| f.starts_with(&theirs) || f.starts_with(&ours)), "nothing is left beside them");
    let copied: Vec<String> = all(&ours).keys().map(|f| f.strip_prefix(&ours).unwrap().to_string_lossy().replace('\\', "/")).collect();
    assert_eq!(copied, ["library/images/picture", "library/personal.excalidrawlib", "settings.json"]);
    let settings: Value = serde_json::from_str(&std::fs::read_to_string(ours.join("settings.json")).unwrap()).unwrap();
    assert_eq!(settings, json!({ "dark": true, "skip_first_steps": true, "language": "de-DE", "ai": { "service": "OpenAi" } }));

    let mut h = start_in(Some(ours.clone()), None);
    assert!(h.state().prefs.dark && h.state().prefs.language == "de-DE");
    assert_eq!(h.state_mut().library.items().len(), 1);
    assert!(h.state().at_home(), "their unsaved work is theirs to recover");
    assert!(!h.state().prefs.ai.has_key());
    // it's changed, saved, left unsaved and closed
    h.state_mut().prefs.dark = false;
    h.state_mut().new_project("Acme", "Commerce", "Business");
    h.run_steps(300);
    assert!(all(&ours).keys().any(|f| f.starts_with(ours.join("recovery")) && f.extension().is_some_and(|e| e == "excalipanel")), "it's kept for after a crash");
    assert!(ours.join("windows").read_dir().unwrap().count() == 1, "AI apps find this window here");
    leave(&mut h);
    drop(h);
    assert_eq!(all(&theirs), before);

    // only the first time
    std::fs::write(theirs.join("settings.json"), r#"{"dark":true}"#).unwrap();
    assert!(!identity::begin_with(&theirs, &ours));
    assert!(!start_in(Some(ours), None).state().prefs.dark);
}

#[test]
fn without_the_other_app_it_starts_as_new() {
    let dir = folder("alone");
    let ours = dir.join(ID);
    assert!(!identity::begin_with(&dir.join(UPSTREAM_ID), &ours) && !ours.exists());
    // nothing of use in it
    std::fs::create_dir_all(dir.join(UPSTREAM_ID)).unwrap();
    assert!(!identity::begin_with(&dir.join(UPSTREAM_ID), &ours) && !ours.exists());
    std::fs::write(dir.join(UPSTREAM_ID).join("settings.json"), "{ half").unwrap();
    assert!(!identity::begin_with(&dir.join(UPSTREAM_ID), &ours) && !ours.exists());
}

/// Describes a release to whoever asks, and counts how often that was.
fn server(release: Value) -> (String, Arc<AtomicUsize>) {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}/latest", l.local_addr().unwrap());
    let asked = Arc::new(AtomicUsize::new(0));
    let n = asked.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let mut s = s.unwrap();
            BufReader::new(s.try_clone().unwrap()).lines().map_while(Result::ok).take_while(|l| !l.is_empty()).for_each(drop);
            n.fetch_add(1, Ordering::Relaxed);
            let body = release.to_string();
            let _ = write!(s, "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        }
    });
    (at, asked)
}

fn release(id: &str, repository: &str) -> Value {
    let files = ["-99.0.0-setup.exe", "-99.0.0-portable.zip", "-x86_64.AppImage"].map(|end| {
        let address = format!("{repository}/releases/download/v99.0.0/{id}{end}");
        json!({ "name": format!("{id}{end}"), "size": 10, "digest": format!("sha256:{}", "0".repeat(64)), "browser_download_url": address })
    });
    json!({ "tag_name": "v99.0.0", "html_url": format!("{repository}/releases/tag/v99.0.0"), "assets": files })
}

/// With a server that has a release of the other app, and one with a release of this one.
#[test]
fn releases_of_the_other_app_change_nothing() {
    let dir = folder("updates");
    let mut h = start_in(Some(dir.join("settings")), None);
    // as it's built, there's nothing that could look
    assert!(identity::CHANNEL.is_none() && Updates::new().is_none());
    push(&mut h, "Help");
    assert_eq!((h.query_all_by_label("Check for updates").count(), h.query_all_by_label("Updates").count()), (0, 1));
    push(&mut h, "Updates");
    h.run_steps(3);
    assert_eq!(h.query_all_by_label_contains(NAME).count(), 1);
    assert_eq!(h.query_all_by_label_contains(UPSTREAM).count(), 1);
    assert_eq!(h.query_all_by_label("Check for updates automatically").count(), 0);
    shot(&mut h, "240-updates-off");
    h.state_mut().dialog = None;

    let mut look = |release: Value| {
        let (at, asked) = server(release);
        h.state_mut().updates = Some(Updates::of(dir.join("app.exe"), &at));
        // by itself, as it's the first time
        for _ in 0..500 {
            h.run_steps(2);
            let state = &h.state().updates.as_ref().unwrap().state;
            if !matches!(state, State::Idle | State::Looking(_)) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(asked.load(Ordering::Relaxed), 1);
        h.run_steps(3);
        let offered = h.query_all_by_label("Update to 99.0.0").count();
        let newest = matches!(h.state().updates.as_ref().unwrap().state, State::Newest);
        (offered, newest)
    };
    assert_eq!(look(release(UPSTREAM_ID, UPSTREAM_REPOSITORY)), (0, true));
    // with the channel turned on this one is offered, as it's the app's own
    assert_eq!(look(release(ID, "https://github.com/someone/else")), (1, false));
}

/// What AI apps know of the other app stays, and this one has another name there.
#[test]
fn ai_apps_know_both() {
    let dir = folder("ai-apps");
    let places = Places::within(&dir);
    let me = Path::new("/apps/excalipanel");
    let theirs = json!({ "mcpServers": { "excalidraw": { "command": "/apps/excalidraw-rs", "args": ["--mcp"] } } });
    std::fs::create_dir_all(dir.join(".cursor")).unwrap();
    std::fs::write(dir.join(".cursor/mcp.json"), theirs.to_string()).unwrap();
    assert!(link(Client::Cursor, &places, me).unwrap().contains("name=excalipanel&"));
    assert!(link(Client::VsCode, &places, me).unwrap().contains("%22name%22%3A%22excalipanel%22"));
}

/// The program itself, as an AI app starts it.
#[test]
fn the_program_says_who_it_is() {
    use std::process::{Command, Stdio};
    let program = Path::new(env!("CARGO_BIN_EXE_excalipanel"));
    assert_eq!(program.file_stem().unwrap(), ID);
    let dir = folder("program");
    let mut c = Command::new(program);
    c.arg("--mcp").env("XDG_CONFIG_HOME", &dir).env("APPDATA", &dir).env("HOME", &dir).env("USERPROFILE", &dir);
    let mut c = c.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let ask = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2025-06-18" } });
    writeln!(c.stdin.take().unwrap(), "{ask}").unwrap();
    let answer: Value = serde_json::from_slice(&c.wait_with_output().unwrap().stdout).unwrap();
    assert_eq!(answer["result"]["serverInfo"]["name"], ID);
    assert_eq!(answer["result"]["serverInfo"]["title"], NAME);
    assert_eq!(excalidraw_rs::app::default_data_dir().unwrap().file_name().unwrap(), ID);
}

/// The other app's names are only left where they tell of it.
#[test]
fn installers_have_names_of_their_own() {
    let files = ["installer/setup.iss", "installer/build.ps1", "linux/appimage.sh", "linux/build.ps1", "linux/Dockerfile", "linux/excalipanel.desktop", "linux/excalipanel.xml", "build.rs"];
    for f in files {
        for l in text(f).lines() {
            let tells = ["Made from", "which this app was made from", "such as Excalidraw RS"].iter().any(|t| l.contains(t));
            let theirs = ["excalidraw-rs", "Excalidraw RS", "ExcalidrawRS", "Venom-a", "6F0C1B52"].iter().any(|n| l.contains(n));
            assert!(tells || !theirs, "{f}: {l}");
        }
    }
    let setup = text("installer/setup.iss");
    assert!(setup.contains(r#"Subkey: "Software\Classes\.excalipanel"; ValueType: string; ValueData: "Excalipanel.Project""#));
    // it doesn't take drawings from another app unless it's told to
    assert!(setup.contains(r#"Name: "filesother"; Description: "{cm:AssocFileExtension,Excalipanel,.excalidraw}"; Flags: unchecked; Check: OtherApp"#));
    let desktop = text("linux/excalipanel.desktop");
    for l in ["Name=Excalipanel", "Exec=excalipanel %F", "StartupWMClass=excalipanel", "Icon=excalipanel"] {
        assert!(desktop.lines().any(|d| d == l), "{l}");
    }
    let types = text("linux/excalipanel.xml");
    assert!(desktop.contains("application/vnd.excalipanel+json;") && types.contains(r#"type="application/vnd.excalipanel+json""#));
    assert!(types.contains(r#"<glob pattern="*.excalipanel"/>"#) && !types.contains("\"*.excalidraw\""));
}

/// It's clear what this was made from, and all of its notices are there.
#[test]
fn notices_are_kept() {
    let license = text("LICENSE");
    assert!(license.contains("Copyright (c) 2026 Venom-a") && license.contains("Copyright (c) 2020 Excalidraw"));
    for f in ["FONTS.txt", "LIBRARIES.txt", "excalidraw-LICENSE.txt", "perfect-freehand-LICENSE.txt", "roughjs-LICENSE.txt"] {
        assert!(!text(&format!("licenses/{f}")).is_empty());
    }
    let readme = text("README.md");
    assert!(readme.starts_with("# Excalipanel\n") && readme.contains(&format!("This is a fork of [{UPSTREAM}]({UPSTREAM_REPOSITORY})")));
    assert!(!readme.contains("releases/latest"), "there's nothing to download yet");
}

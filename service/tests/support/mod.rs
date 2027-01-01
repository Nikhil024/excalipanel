//! A server with everything it needs, an identity provider that says whatever a test wants, and people who use both over HTTP.
#![allow(dead_code)]

pub mod bao;
pub mod company;
pub mod receiver;
pub mod saml;

use excalidraw_rs::architecture::shared::{Deed, Delta, Request};
use excalidraw_rs::architecture::{Command, Id, Kind, Model, Project};
use excalidraw_rs::architecture_ui::example;
use excalidraw_rs::model::new_id;
use excalipanel_service::config::{Config, Provider};
use excalipanel_service::sql::{Address, Connection, How};
use excalipanel_service::{Service, api};
use openidconnect::core::*;
use openidconnect::{
    Audience, AuthUrl, EmptyAdditionalClaims, EmptyAdditionalProviderMetadata, EndUserEmail, EndUserName, IssuerUrl, JsonWebKeyId, JsonWebKeySetUrl, LocalizedClaim, Nonce, PrivateSigningKey, ResponseTypes, StandardClaims, SubjectIdentifier, TokenUrl,
};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Friday, 2027-01-01 at noon.
pub const START: i64 = 1_798_804_800_000;
pub const DAY: i64 = 24 * 60 * 60 * 1000;

pub fn runtime() -> &'static tokio::runtime::Runtime {
    static R: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    R.get_or_init(|| tokio::runtime::Runtime::new().unwrap())
}

pub fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("excalipanel-service-{name}-{}", new_id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Where the data of a folder is if it isn't in there: each folder has a schema of its own in what `EXCALIPANEL_TEST_DATABASE` says, such as
/// `postgres://postgres:secret@127.0.0.1:5432/tests`. Without that everything is in files. So is what begins with a file that's there already.
pub fn database(data: &Path) -> Option<Address> {
    let a = Address::read(&database_at(data)?, None).unwrap();
    power_cut(data);
    Some(a)
}

/// Whoever had the database of a folder doesn't any more, as if their computer had lost its power. With files there's nothing to do for that.
pub fn power_cut(data: &Path) {
    if let Some(a) = database_at(data) {
        let (a, name) = (Address::read(&format!("{a}&application_name=tests"), None).unwrap(), schema_of(data));
        Connection::to(&a, How::Beside).unwrap().query_row("SELECT count(pg_terminate_backend(pid)) FROM pg_stat_activity WHERE application_name = ?", [name], |_| Ok(())).unwrap();
    }
}

/// Takes a trigger away again. Only Postgres wants to know which table it's of.
pub fn end_trigger(db: &Connection, name: &str, table: &str) {
    let of = if matches!(db, Connection::File(_)) { String::new() } else { format!(" ON {table}") };
    db.execute_batch(&format!("DROP TRIGGER \"{name}\"{of}")).unwrap();
}

fn schema_of(data: &Path) -> String {
    format!("t_{}_{}", std::process::id(), &excalipanel_service::print_of(data.to_str().unwrap())[..16])
}

/// The same as it's set.
pub fn database_at(data: &Path) -> Option<String> {
    static BASE: OnceLock<Option<String>> = OnceLock::new();
    let base = BASE.get_or_init(|| {
        let b = std::env::var("EXCALIPANEL_TEST_DATABASE").ok().filter(|b| !b.is_empty())?;
        // what's left of tests that are over
        let db = Connection::to(&Address::read(&b, None).unwrap(), How::Beside).unwrap();
        let q = "SELECT nspname FROM pg_namespace WHERE substr(nspname, 1, 2) = 't_'";
        let all: Vec<String> = db.prepare(q).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        for s in all.iter().filter(|s| !Path::new("/proc").join(s.split('_').nth(1).unwrap_or_default()).exists()) {
            let _ = db.execute_batch(&format!("DROP SCHEMA {s} CASCADE;"));
        }
        Some(b)
    }).as_ref()?;
    if data.join("server.db").exists() || FILES.load(Ordering::SeqCst) {
        return None;
    }
    let schema = schema_of(data);
    Connection::to(&Address::read(base, None).unwrap(), How::Beside).unwrap().execute_batch(&format!("CREATE SCHEMA IF NOT EXISTS {schema};")).unwrap();
    let and = if base.contains('?') { '&' } else { '?' };
    Some(format!("{base}{and}options=-csearch_path%3D{schema}&application_name={schema}"))
}

static FILES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// For tests of what there only is with files, whatever the others go by.
pub fn only_files() {
    FILES.store(true, Ordering::SeqCst);
}

pub fn listen(r: axum::Router) -> SocketAddr {
    listen_until(r).0
}

/// Until it's told to stop.
fn listen_until(r: axum::Router) -> (SocketAddr, tokio::task::AbortHandle) {
    let l = runtime().block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
    let at = l.local_addr().unwrap();
    (at, runtime().spawn(async move { axum::serve(l, r.into_make_service_with_connect_info::<SocketAddr>()).await }).abort_handle())
}

// --------------------------------------------------------------- the identity provider

/// Who signs in next at the provider.
#[derive(Clone, Debug)]
pub struct Person {
    pub subject: String,
    pub email: String,
    pub verified: bool,
    pub name: String,
}

type Codes = Arc<Mutex<HashMap<String, (Person, String, String)>>>;

#[derive(Clone)]
pub struct Idp {
    pub address: String,
    pub next: Arc<Mutex<Option<Person>>>,
    codes: Codes,
}

fn key() -> &'static CoreRsaPrivateSigningKey {
    static K: OnceLock<CoreRsaPrivateSigningKey> = OnceLock::new();
    K.get_or_init(|| {
        use rsa::pkcs1::{EncodeRsaPrivateKey, LineEnding};
        let k = rsa::PrivateKey::new(&mut rsa::rand_core::UnwrapErr(rand::rngs::SysRng), 2048).unwrap();
        CoreRsaPrivateSigningKey::from_pem(&k.to_pkcs1_pem(LineEnding::LF).unwrap(), Some(JsonWebKeyId::new("one".into()))).unwrap()
    })
}

impl Idp {
    pub fn start() -> Idp {
        use axum::extract::{Form, Query, State};
        use axum::response::{IntoResponse, Redirect};
        use axum::routing::{get, post};
        let idp = Idp { address: String::new(), next: Arc::default(), codes: Arc::default() };
        let l = runtime().block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
        let address = format!("http://{}", l.local_addr().unwrap());
        let idp = Idp { address: address.clone(), ..idp };
        let me = idp.clone();
        let r = axum::Router::new()
            .route("/.well-known/openid-configuration", get(async |State(i): State<Idp>| {
                let url = |p: &str| format!("{}{p}", i.address);
                let m = CoreProviderMetadata::new(
                    IssuerUrl::new(i.address.clone()).unwrap(),
                    AuthUrl::new(url("/authorize")).unwrap(),
                    JsonWebKeySetUrl::new(url("/keys")).unwrap(),
                    vec![ResponseTypes::new(vec![CoreResponseType::Code])],
                    vec![CoreSubjectIdentifierType::Public],
                    vec![CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256],
                    EmptyAdditionalProviderMetadata {},
                ).set_token_endpoint(Some(TokenUrl::new(url("/token")).unwrap()));
                axum::Json(m)
            }))
            .route("/keys", get(async || axum::Json(CoreJsonWebKeySet::new(vec![key().as_verification_key()]))))
            .route("/authorize", get(async |State(i): State<Idp>, Query(q): Query<HashMap<String, String>>| {
                let Some(p) = i.next.lock().unwrap().clone() else { return "Sign in here".into_response() };
                assert_eq!(q["code_challenge_method"], "S256");
                let code = new_id();
                i.codes.lock().unwrap().insert(code.clone(), (p, q["nonce"].clone(), q["code_challenge"].clone()));
                Redirect::to(&format!("{}?code={code}&state={}", q["redirect_uri"], q["state"])).into_response()
            }))
            .route("/token", post(async |State(i): State<Idp>, Form(f): Form<HashMap<String, String>>| {
                use base64::Engine;
                use sha2::Digest;
                let Some((p, nonce, challenge)) = i.codes.lock().unwrap().remove(&f["code"]) else { return axum::http::StatusCode::BAD_REQUEST.into_response() };
                let made = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(f["code_verifier"].as_bytes()));
                assert_eq!(made, challenge, "nobody else can use the code");
                let mut name = LocalizedClaim::new();
                name.insert(None, EndUserName::new(p.name));
                let claims = StandardClaims::new(SubjectIdentifier::new(p.subject)).set_email(Some(EndUserEmail::new(p.email))).set_email_verified(Some(p.verified)).set_name(Some(name));
                let now = chrono::Utc::now();
                let claims = CoreIdTokenClaims::new(IssuerUrl::new(i.address.clone()).unwrap(), vec![Audience::new("excalipanel".into())], now + chrono::Duration::minutes(5), now, claims, EmptyAdditionalClaims {}).set_nonce(Some(Nonce::new(nonce)));
                let id = CoreIdToken::new(claims, key(), CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256, None, None).unwrap();
                axum::Json(json!({ "access_token": "x", "token_type": "Bearer", "id_token": id.to_string() })).into_response()
            }))
            .with_state(me);
        runtime().spawn(async move { axum::serve(l, r).await });
        idp
    }
}

// ------------------------------------------------------------------------- the server

pub struct Server {
    pub s: Arc<Service>,
    pub idp: Idp,
    pub address: String,
    pub time: Arc<AtomicI64>,
    pub data: PathBuf,
    pub wire: Wire,
    stop: tokio::task::AbortHandle,
}

/// What's between people and the server. It can be cut, and then nobody gets through.
pub struct Wire {
    pub port: u16,
    to: Arc<Mutex<Option<u16>>>,
    open: Arc<Mutex<Vec<std::net::TcpStream>>>,
    cut: Arc<std::sync::atomic::AtomicBool>,
}

impl Wire {
    fn new() -> Wire {
        use std::net::{Shutdown, TcpListener, TcpStream};
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let w = Wire { port: l.local_addr().unwrap().port(), to: Arc::default(), open: Arc::default(), cut: Arc::default() };
        let (to, open, cut) = (w.to.clone(), w.open.clone(), w.cut.clone());
        std::thread::spawn(move || {
            for c in l.incoming().map_while(Result::ok) {
                let Some(port) = to.lock().unwrap().filter(|_| !cut.load(Ordering::SeqCst)) else { continue };
                let Ok(s) = TcpStream::connect(("127.0.0.1", port)) else { continue };
                let _ = (c.set_nodelay(true), s.set_nodelay(true));
                open.lock().unwrap().extend([c.try_clone().unwrap(), s.try_clone().unwrap()]);
                for (mut a, mut b) in [(c.try_clone().unwrap(), s.try_clone().unwrap()), (s, c)] {
                    std::thread::spawn(move || {
                        let _ = std::io::copy(&mut a, &mut b);
                        let _ = b.shutdown(Shutdown::Write);
                    });
                }
            }
        });
        w
    }

    pub fn cut(&self) {
        self.cut.store(true, Ordering::SeqCst);
        for c in self.open.lock().unwrap().drain(..) {
            let _ = c.shutdown(std::net::Shutdown::Both);
        }
    }

    pub fn mend(&self) {
        self.cut.store(false, Ordering::SeqCst);
    }
}

/// An answer: its status, and what's in it as JSON or as text.
#[derive(Clone, Debug)]
pub struct Answer {
    pub status: u16,
    pub json: Value,
    pub text: String,
    pub headers: Vec<(String, String)>,
}

impl Answer {
    #[track_caller]
    pub fn ok(self) -> Value {
        assert!(self.status < 300, "{}: {}", self.status, self.text);
        self.json
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|h| h.0 == name).map(|h| h.1.as_str())
    }
}

/// Sends something and doesn't follow where it's sent to.
pub fn http(method: &str, url: &str, headers: &[(&str, &str)], body: Option<(&str, &[u8])>) -> Answer {
    let agent: ureq::Agent = ureq::Agent::config_builder().max_redirects(0).http_status_as_error(false).timeout_global(Some(Duration::from_secs(20))).build().into();
    let mut r = ureq::http::Request::builder().method(method).uri(url);
    for (k, v) in headers {
        r = r.header(*k, *v);
    }
    let mut a = match body {
        Some((mime, b)) => agent.run(r.header("content-type", mime).body(b).unwrap()),
        None => agent.run(r.body(()).unwrap()),
    }.unwrap();
    let headers = a.headers().iter().map(|(k, v)| (k.to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned())).collect();
    let bytes = a.body_mut().with_config().limit(200 << 20).read_to_vec().unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Answer { status: a.status().as_u16(), json: serde_json::from_str(&text).unwrap_or_default(), text, headers }
}

pub fn person(name: &str) -> Person {
    Person { subject: format!("sub-{}", name.to_lowercase()), email: format!("{}@example.com", name.to_lowercase()), verified: true, name: name.into() }
}

impl Server {
    pub fn start(name: &str) -> Server {
        Server::with(folder(name), |_| {})
    }

    /// The same data again, as after a restart.
    pub fn with(data: PathBuf, change: impl FnOnce(&mut Config)) -> Server {
        let idp = Idp::start();
        let time = Arc::new(AtomicI64::new(START));
        // people reach it over a wire that can be cut
        let wire = Wire::new();
        let address = format!("http://127.0.0.1:{}", wire.port);
        let mut c = Config::at(data.clone(), &address);
        c.database = database(&data);
        c.provider = Some(Provider { issuer: idp.address.clone(), client: "excalipanel".into(), secret: "shared".into(), name: "Test".into() });
        change(&mut c);
        let t = time.clone();
        let s = Service::open(c, Arc::new(move || t.load(Ordering::SeqCst))).unwrap();
        let (to, stop) = listen_until(api::router(s.clone()));
        *wire.to.lock().unwrap() = Some(to.port());
        Server { s, idp, address, time, data, wire, stop }
    }

    /// Has another one answer at the same address.
    pub fn serve(&mut self, s: Arc<Service>) {
        self.stop.abort();
        self.wire.cut();
        let (at, stop) = listen_until(api::router(s.clone()));
        *self.wire.to.lock().unwrap() = Some(at.port());
        self.wire.mend();
        (self.s, self.stop) = (s, stop);
    }

    /// Has another server take its place at the same address, with other data.
    pub fn go_on_with(&mut self, data: PathBuf) {
        let c = Config { data: data.clone(), database: database(&data), ..self.s.config.clone() };
        let t = self.time.clone();
        self.s = Service::open(c, Arc::new(move || t.load(Ordering::SeqCst))).unwrap();
        self.data = data;
        *self.wire.to.lock().unwrap() = Some(listen(api::router(self.s.clone())).port());
    }

    /// All that's kept, as somebody finds it who has the disk or a backup.
    pub fn kept(&self) -> Vec<u8> {
        if self.s.config.database.is_some() {
            let at = self.data.join(format!("{}.db", new_id()));
            excalipanel_service::backups::write(&self.s.store, &at).unwrap();
            return std::fs::read(at).unwrap();
        }
        self.s.store.db().execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
        std::fs::read(self.data.join("server.db")).unwrap()
    }

    pub fn pass(&self, ms: i64) {
        self.time.fetch_add(ms, Ordering::SeqCst);
    }

    /// Signs in as a browser does, step by step, and gives the last answer with the cookies.
    pub fn browser(&self, p: Person, path: &str) -> (Answer, Vec<(String, String)>) {
        *self.idp.next.lock().unwrap() = Some(p);
        let mut cookies: Vec<(String, String)> = vec![];
        let mut url = format!("{}{path}", self.address);
        for _ in 0..6 {
            let jar = cookies.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ");
            let ours = url.starts_with(&self.address);
            let own = [("cookie", jar.as_str())];
            let a = http("GET", &url, if ours { &own } else { &[] }, None);
            for (_, v) in a.headers.iter().filter(|h| ours && h.0 == "set-cookie") {
                let (k, v) = v.split(';').next().unwrap().split_once('=').unwrap();
                cookies.retain(|c| c.0 != k);
                cookies.push((k.into(), v.into()));
            }
            match a.header("location").filter(|_| (300..400).contains(&a.status)) {
                Some(to) if to.starts_with('/') => return (a, cookies),
                Some(to) if to.starts_with("http://127.0.0.1") && to.contains("/signed-in?") => return (a, cookies),
                Some(to) => url = to.into(),
                None => return (a, cookies),
            }
        }
        panic!("it goes round in circles");
    }

    /// Somebody who's signed in, without going through the provider.
    pub fn user(&self, name: &str) -> User {
        let p = person(name);
        let id = self.s.known_user("test", &p.subject, &p.email, Some(name)).unwrap();
        let token = self.s.add_session(&id, "Tests").unwrap();
        User { id, token, address: self.address.clone() }
    }

    /// The same person as the identity provider has, so that they can also come by browser.
    pub fn browser_user(&self, name: &str) -> User {
        let p = person(name);
        let id = self.s.known_user(&self.idp.address, &p.subject, &p.email, Some(name)).unwrap();
        User { token: self.s.add_session(&id, "Tests").unwrap(), id, address: self.address.clone() }
    }

    /// Listens with a link, as a browser that shows it does.
    pub fn watch(&self, link: &str, session: Option<&str>) -> Events {
        follow(&format!("{}/view/{link}/events", self.address), session.map(|s| ("x-excalipanel-link", s.to_string())))
    }

    /// Puts somebody into an organization, as an invitation does.
    pub fn join(&self, organization: &str, u: &User, role: &str, everywhere: &str) {
        self.s.store.db().execute("INSERT INTO members (organization, user, role, everywhere, joined) VALUES (?, ?, ?, ?, ?)", (organization, &u.id, role, everywhere, START)).unwrap();
    }
}

#[derive(Clone, Debug)]
pub struct User {
    pub id: Id,
    pub token: String,
    pub address: String,
}

impl User {
    pub fn send(&self, method: &str, path: &str, body: Option<Value>) -> Answer {
        let auth = format!("Bearer {}", self.token);
        let body = body.map(|b| b.to_string());
        http(method, &format!("{}/api{path}", self.address), &[("authorization", &auth)], body.as_ref().map(|b| ("application/json", b.as_bytes())))
    }
    pub fn get(&self, path: &str) -> Answer {
        self.send("GET", path, None)
    }

    pub fn organization(&self, name: &str) -> Id {
        self.send("POST", "/organizations", Some(json!({ "name": name }))).ok()["id"].as_str().unwrap().into()
    }

    /// The example, as a landscape of an organization.
    pub fn landscape(&self, organization: &str) -> Id {
        self.publish(organization, &example())
    }

    pub fn publish(&self, organization: &str, p: &Project) -> Id {
        let v: Value = serde_json::from_str(&p.to_file()).unwrap();
        self.send("POST", &format!("/organizations/{organization}/landscapes"), Some(json!({ "request": new_id(), "project": v }))).ok()["id"].as_str().unwrap().into()
    }

    pub fn open(&self, landscape: &str) -> Copy {
        let v = self.get(&format!("/landscapes/{landscape}/project?reads=3")).ok();
        Copy { user: self.clone(), landscape: landscape.into(), seq: v["seq"].as_u64().unwrap(), p: serde_json::from_value(v["project"].clone()).unwrap() }
    }

    pub fn ask(&self, landscape: &str, r: &Request) -> Answer {
        self.send("POST", &format!("/landscapes/{landscape}/requests"), Some(serde_json::to_value(r).unwrap()))
    }

    /// Adds a document with one file that says this. Gives the path of the file.
    pub fn attach(&self, landscape: &str, words: &str) -> String {
        let auth = format!("Bearer {}", self.token);
        let path = format!("/landscapes/{landscape}/files/attached-file");
        let a = http("PUT", &format!("{}/api{path}", self.address), &[("authorization", &auth)], Some(("application/octet-stream", words.as_bytes())));
        assert_eq!(a.status, 204, "{}", a.text);
        let d = json!({ "document": { "id": "attached-to", "title": "With a file", "text": "", "attachments": { "attached-file": { "name": "a.svg", "size": words.len() } } } });
        self.open(landscape).does(vec![Command::Put { record: serde_json::from_value(d).unwrap() }]).ok();
        path
    }

    /// Listens to what happens after a change.
    pub fn listen(&self, landscape: &str, after: u64) -> Events {
        follow(&format!("{}/api/landscapes/{landscape}/events?after={after}&reads=3", self.address), Some(("authorization", format!("Bearer {}", self.token))))
    }
}

/// Another program, with a key.
#[derive(Clone, Debug)]
pub struct Program {
    pub id: Id,
    pub key: String,
    pub address: String,
}

impl Program {
    pub fn send(&self, method: &str, path: &str, body: Option<Value>) -> Answer {
        self.with(method, path, body, &[])
    }
    pub fn get(&self, path: &str) -> Answer {
        self.send("GET", path, None)
    }
    /// With headers of its own.
    pub fn with(&self, method: &str, path: &str, body: Option<Value>, headers: &[(&str, &str)]) -> Answer {
        let auth = format!("Bearer {}", self.key);
        let mut all = vec![("authorization", auth.as_str())];
        all.extend(headers);
        let body = body.map(|b| b.to_string());
        http(method, &format!("{}/api/v1{path}", self.address), &all, body.as_ref().map(|b| ("application/json", b.as_bytes())))
    }
}

impl User {
    /// Lets other programs into an organization, and makes a key. `landscapes` are the only ones it's for, if there are any.
    pub fn program(&self, organization: &str, name: &str, level: &str, landscapes: &[&str]) -> Program {
        self.send("PATCH", &format!("/organizations/{organization}"), Some(json!({ "settings": { "integrations": true } }))).ok();
        let some = (!landscapes.is_empty()).then_some(landscapes);
        let k = self.send("POST", &format!("/organizations/{organization}/keys"), Some(json!({ "name": name, "level": level, "landscapes": some }))).ok();
        Program { id: k["id"].as_str().unwrap().into(), key: k["key"].as_str().unwrap().into(), address: self.address.clone() }
    }
}

pub fn follow(url: &str, header: Option<(&str, String)>) -> Events {
    let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
    let mut r = agent.get(url);
    if let Some((k, v)) = header {
        r = r.header(k, v);
    }
    let a = r.call().unwrap();
    let status = a.status().as_u16();
    let (send, get) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut name = String::new();
        for line in BufReader::new(a.into_body().into_reader()).lines().map_while(Result::ok) {
            if let Some(n) = line.strip_prefix("event:") {
                name = n.trim().into();
            } else if let Some(d) = line.strip_prefix("data:")
                && send.send((name.clone(), serde_json::from_str(d.trim()).unwrap_or(Value::Null))).is_err()
            {
                return;
            }
        }
        let _ = send.send(("end".into(), Value::Null));
    });
    Events { status, get }
}

pub struct Events {
    pub status: u16,
    pub get: std::sync::mpsc::Receiver<(String, Value)>,
}

impl Events {
    /// Whether it ends without a word about why.
    pub fn closes(&self) -> bool {
        loop {
            match self.next().0.as_str() {
                "end" => return true,
                "no-access" => return false,
                _ => {}
            }
        }
    }

    #[track_caller]
    pub fn next(&self) -> (String, Value) {
        self.get.recv_timeout(Duration::from_secs(10)).expect("something happens")
    }

    /// The next one with a name, past others.
    #[track_caller]
    pub fn wait(&self, name: &str) -> Value {
        loop {
            let (n, v) = self.next();
            if n == name {
                return v;
            }
            assert_ne!(n, "end", "it ended while waiting for {name}");
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.get.recv_timeout(Duration::from_millis(400)).is_err()
    }
}

/// A landscape as somebody has it open.
pub struct Copy {
    pub user: User,
    pub landscape: Id,
    pub seq: u64,
    pub p: Project,
}

impl Copy {
    pub fn request(&self, deed: Deed) -> Request {
        Request { id: new_id(), base: self.seq, deed }
    }
    pub fn change(&self, c: Vec<Command>) -> Request {
        self.request(Deed::Change { draft: None, label: "Change".into(), commands: c })
    }
    pub fn ask(&self, deed: Deed) -> Answer {
        self.user.ask(&self.landscape, &self.request(deed))
    }
    pub fn does(&self, c: Vec<Command>) -> Answer {
        self.user.ask(&self.landscape, &self.change(c))
    }
    pub fn take(&mut self, v: &Value) {
        let d: Delta = serde_json::from_value(v.clone()).unwrap();
        assert_eq!(d.seq, self.seq + 1);
        d.apply(&mut self.p).unwrap();
        self.seq = d.seq;
    }
    pub fn refresh(&mut self) {
        *self = self.user.open(&self.landscape);
    }
    pub fn id(&self, name: &str) -> Id {
        id(&self.p.model, name)
    }
}

pub fn id(m: &Model, name: &str) -> Id {
    let o = m.objects.values().find(|o| o.name == name).map(|o| o.id.clone());
    o.or_else(|| m.diagrams.values().find(|d| d.name == name).map(|d| d.id.clone()))
        .or_else(|| m.connections.values().find(|c| c.name == name).map(|c| c.id.clone()))
        .or_else(|| m.flows.values().find(|c| c.name == name).map(|c| c.id.clone()))
        .or_else(|| m.teams.values().find(|c| c.name == name).map(|c| c.id.clone()))
        .or_else(|| m.tags.values().find(|c| c.name == name).map(|c| c.id.clone()))
        .unwrap_or_else(|| panic!("no {name}"))
}

pub fn patch(kind: Kind, id: &str, v: Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

pub fn rename(id: &str, to: &str) -> Vec<Command> {
    vec![patch(Kind::Object, id, json!({ "name": to }))]
}

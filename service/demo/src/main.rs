//! Everything on your own computer, to try it: a server with a landscape in it, three people to be, and somebody who confirms who they are, which
//! is what an identity provider does otherwise. Nothing is reachable from outside, and all of it is gone once it's stopped.
//!
//!     cargo run --release -p excalipanel-demo
//!
//! Never put this anywhere else: whoever can open it can be anybody.

use axum::extract::{Form, Query, State};
use axum::response::{Html, IntoResponse, Redirect};
use axum::routing::{get, post};
use base64::Engine;
use excalidraw_rs::architecture::{Id, Project};
use excalipanel_service::config::{Config, Provider};
use excalipanel_service::keys::{Level, NewKey};
use excalipanel_service::{Service, api, jobs, new_id, real_clock};
use openidconnect::core::*;
use openidconnect::{
    Audience, AuthUrl, EmptyAdditionalClaims, EmptyAdditionalProviderMetadata, EndUserEmail, EndUserName, IssuerUrl, JsonWebKeyId, JsonWebKeySetUrl, LocalizedClaim, Nonce, PrivateSigningKey, ResponseTypes, StandardClaims, SubjectIdentifier, TokenUrl,
};
use serde_json::{Value, json};
use sha2::Digest;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const PEOPLE: [(&str, &str, &str); 3] = [("Ann", "admin", "looks after it all"), ("Ben", "editor", "changes things"), ("Cleo", "viewer", "looks, and comments")];

type Asked = HashMap<String, String>;

/// Confirms that you're whoever you say you are.
struct Confirms {
    address: String,
    key: CoreRsaPrivateSigningKey,
    codes: Mutex<HashMap<String, (String, Asked)>>,
}

async fn about(State(c): State<Arc<Confirms>>) -> impl IntoResponse {
    let url = |p: &str| format!("{}{p}", c.address);
    axum::Json(CoreProviderMetadata::new(
        IssuerUrl::new(c.address.clone()).unwrap(),
        AuthUrl::new(url("/authorize")).unwrap(),
        JsonWebKeySetUrl::new(url("/keys")).unwrap(),
        vec![ResponseTypes::new(vec![CoreResponseType::Code])],
        vec![CoreSubjectIdentifierType::Public],
        vec![CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256],
        EmptyAdditionalProviderMetadata {},
    ).set_token_endpoint(Some(TokenUrl::new(url("/token")).unwrap())))
}

/// Asks who you want to be, and sends you back as that.
async fn authorize(State(c): State<Arc<Confirms>>, Query(mut q): Query<Asked>) -> impl IntoResponse {
    let Some(who) = q.remove("who").filter(|w| PEOPLE.iter().any(|p| p.0 == w)) else {
        let again = serde_urlencoded::to_string(&q).unwrap_or_default();
        let all: String = PEOPLE.iter().map(|(n, _, what)| format!("<p><a href=\"/authorize?{}&amp;who={n}\">{n}</a> {what}</p>", again.replace('&', "&amp;").replace('"', "&quot;"))).collect();
        return Html(format!("<!doctype html><meta charset=utf-8><meta name=viewport content=\"width=device-width\"><title>Who are you?</title><style>body{{font:18px system-ui;max-width:30rem;margin:15vh auto;padding:0 1rem}}a{{display:inline-block;padding:.5rem 1.2rem;margin-right:.6rem;border-radius:.6rem;background:#5b57d1;color:#fff;text-decoration:none}}</style><h1>Who do you want to be?</h1>{all}<p>Only for trying it out. To be two at once, use another browser or a private window.</p>")).into_response();
    };
    let get = |k: &str| q.get(k).cloned().unwrap_or_default();
    let code = new_id();
    let to = format!("{}?{}", get("redirect_uri"), serde_urlencoded::to_string([("code", code.as_str()), ("state", &get("state"))]).unwrap_or_default());
    if !to.starts_with("http://localhost:") {
        return "That isn't here".into_response();
    }
    c.codes.lock().unwrap().insert(code, (who, q));
    Redirect::to(&to).into_response()
}

async fn token(State(c): State<Arc<Confirms>>, Form(f): Form<Asked>) -> impl IntoResponse {
    let refused = axum::http::StatusCode::BAD_REQUEST;
    let Some((who, q)) = f.get("code").and_then(|k| c.codes.lock().unwrap().remove(k)) else { return refused.into_response() };
    let made = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(f.get("code_verifier").map(String::as_bytes).unwrap_or_default()));
    if q.get("code_challenge") != Some(&made) {
        return refused.into_response();
    }
    let mut name = LocalizedClaim::new();
    name.insert(None, EndUserName::new(who.clone()));
    let claims = StandardClaims::new(SubjectIdentifier::new(who.clone())).set_email(Some(EndUserEmail::new(email(&who)))).set_email_verified(Some(true)).set_name(Some(name));
    let now = chrono::Utc::now();
    let audience = vec![Audience::new("excalipanel".into())];
    let claims = CoreIdTokenClaims::new(IssuerUrl::new(c.address.clone()).unwrap(), audience, now + chrono::Duration::minutes(5), now, claims, EmptyAdditionalClaims {});
    let claims = claims.set_nonce(q.get("nonce").cloned().map(Nonce::new));
    let id = CoreIdToken::new(claims, &c.key, CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256, None, None).unwrap();
    axum::Json(json!({ "access_token": "x", "token_type": "Bearer", "id_token": id.to_string() })).into_response()
}

fn email(who: &str) -> String {
    format!("{}@example.com", who.to_lowercase())
}

/// Asks the server as a program does.
fn ask(address: &str, key: &str, method: &str, path: &str, body: Value) -> Value {
    let r = ureq::http::Request::builder().method(method).uri(format!("{address}{path}")).header("authorization", format!("Bearer {key}")).header("content-type", "application/json");
    let agent: ureq::Agent = ureq::Agent::config_builder().proxy(None).http_status_as_error(false).build().into();
    let mut a = agent.run(r.body(body.to_string()).unwrap()).unwrap();
    let text = a.body_mut().read_to_string().unwrap();
    assert!(a.status().is_success(), "{path}: {text}");
    serde_json::from_str(&text).unwrap_or_default()
}

fn main() {
    let port = std::env::args().nth(1).and_then(|p| p.parse::<u16>().ok()).unwrap_or(8080);
    let run = tokio::runtime::Runtime::new().unwrap();
    let listen = |port: u16| run.block_on(tokio::net::TcpListener::bind(("127.0.0.1", port))).unwrap_or_else(|e| {
        eprintln!("Port {port} can't be used: {e}. Say another one: cargo run --release -p excalipanel-demo -- 8090");
        std::process::exit(1);
    });
    let (web, people) = (listen(port), listen(0));
    let (address, issuer) = (format!("http://localhost:{port}"), format!("http://localhost:{}", people.local_addr().unwrap().port()));

    let key = {
        use rsa::pkcs1::{EncodeRsaPrivateKey, LineEnding};
        let k = rsa::PrivateKey::new(&mut rsa::rand_core::UnwrapErr(rand::rngs::SysRng), 2048).unwrap();
        CoreRsaPrivateSigningKey::from_pem(&k.to_pkcs1_pem(LineEnding::LF).unwrap(), Some(JsonWebKeyId::new("demo".into()))).unwrap()
    };
    let keys = CoreJsonWebKeySet::new(vec![key.as_verification_key()]);
    let c = Arc::new(Confirms { address: issuer.clone(), key, codes: Mutex::default() });
    let r = axum::Router::new().route("/.well-known/openid-configuration", get(about)).route("/keys", get(async move || axum::Json(keys))).route("/authorize", get(authorize)).route("/token", post(token)).with_state(c);
    run.spawn(async move { axum::serve(people, r).await });

    let data = std::env::temp_dir().join(format!("excalipanel-demo-{}", new_id()));
    let mut config = Config::at(data.clone(), &address);
    config.provider = Some(Provider { issuer: issuer.clone(), client: "excalipanel".into(), secret: "demo".into(), name: "the demo".into() });
    // what single sign-on and the log can be tried with, see docs/architecture/single-sign-on.md
    config.outside.inside = vec!["http://localhost:8181".into(), "http://localhost:9000".into()];
    // editing in a browser can be tried with what service/editor/build.sh makes
    config.editor = std::env::var_os("EXCALIPANEL_EDITOR").map(|d| Arc::new(excalipanel_service::browser::Editor::open(d.as_ref()).unwrap()));
    let s = Service::open(config, real_clock()).unwrap();
    let r = api::router(s.clone());
    run.spawn(async move { axum::serve(web, r.into_make_service_with_connect_info::<std::net::SocketAddr>()).await });
    run.spawn(jobs::run(s.clone()));

    let ids: Vec<Id> = PEOPLE.iter().map(|p| s.known_user(&issuer, p.0, &email(p.0), Some(p.0)).unwrap()).collect();
    let ann = s.add_session(&ids[0], "The demo").unwrap();
    let o = s.add_organization(&ids[0], "Acme").unwrap().id;
    for ((_, role, _), id) in PEOPLE.iter().zip(&ids).skip(1) {
        let everywhere = if *role == "viewer" { "view" } else { "edit" };
        s.store.db().execute("INSERT INTO members (organization, user, role, everywhere, joined) VALUES (?, ?, ?, ?, ?)", (&o, id, role, everywhere, s.now())).unwrap();
    }
    // elsewhere that's shown by a record in the DNS
    let q = "INSERT INTO domains (id, organization, domain, word, mode, role, everywhere, created, proven, checked) VALUES (?1, ?2, 'example.com', ?1, 'ask', 'viewer', 'view', ?3, ?3, ?3)";
    s.store.db().execute(q, (new_id(), &o, s.now())).unwrap();
    ask(&address, &ann, "PATCH", &format!("/api/organizations/{o}"), json!({ "settings": { "links": true, "integrations": true, "assistants": "write" } }));
    let p = Project::parse(include_str!("../../../assets/architecture/checkout.excalipanel")).unwrap();
    let l = s.store.add_landscape(&o, &ids[0], None, &p, s.now()).unwrap();
    let k = s.add_key(&o, &ids[0], &NewKey { name: "Demo program".into(), level: Level::Admin, landscapes: None, days: Some(7) }).unwrap().1;

    // something to find in there
    let at = format!("/api/v1/landscapes/{l}");
    let d = ask(&address, &k, "POST", &format!("{at}/drafts"), json!({ "name": "Retire the mail service", "description": "Nothing was sent by it for 90 days." }));
    ask(&address, &k, "PATCH", &format!("{at}/objects/mail?draft={}", d["id"].as_str().unwrap()), json!({ "status": "deprecated", "caption": "Not used any more" }));
    ask(&address, &k, "POST", &format!("{at}/comments"), json!({ "anchor": { "diagram": "business", "object": "bank", "x": 1, "y": 0 }, "category": "question", "text": format!("Which bank is this, <@{}>?", ids[0]) }));
    ask(&address, &k, "POST", &format!("{at}/versions"), json!({ "name": "How it was at first" }));
    let link = ask(&address, &k, "POST", &format!("{at}/links"), json!({ "name": "For anybody", "what": { "kind": "landscape" } }));

    println!("
It runs, only for this computer. Stop it with Ctrl+C, and everything in it is gone.

  Look after it      {address}
                     Sign in as Ann (admin), Ben (editor) or Cleo (viewer)
  In a browser       {}
                     What somebody with a link sees, without signing in
  In the app         cargo run --release
                     Then Shared landscapes on the first page, with {address} as the server
  For programs       {address}/reference
                     curl -H \"Authorization: Bearer {k}\" {address}/api/v1/landscapes
  Single sign-on     {address}/o/{o}/sign-in
  Audit log          {address}/o/{o}/audit
  For an assistant   claude mcp add --transport http excalipanel-demo {address}/mcp
", link["address"].as_str().unwrap_or_default());
    let _ = run.block_on(tokio::signal::ctrl_c());
    let _ = std::fs::remove_dir_all(&data);
}

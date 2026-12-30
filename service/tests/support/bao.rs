//! A key service as OpenBao and Vault are, as far as it's used here. What's done with the real one is in `docs/architecture/encryption.md`.

use super::*;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;

#[derive(Clone, Default)]
pub struct Bao(pub Arc<Mutex<State_>>);

pub struct State_ {
    pub address: String,
    /// The newest version of the key, and the oldest one that still opens something.
    pub newest: usize,
    pub oldest: usize,
    /// What it answers instead of doing anything: 403 if the key was turned off, 503 if it's sealed.
    pub says: Option<u16>,
    pub asked: Vec<String>,
}

impl Default for State_ {
    fn default() -> Self {
        State_ { address: String::new(), newest: 1, oldest: 1, says: None, asked: vec![] }
    }
}

const TOKEN: &str = "s.only-for-tests";

impl Bao {
    pub fn start() -> Bao {
        let b = Bao::default();
        let r = axum::Router::new().route("/v1/{mount}/{what}/{name}", axum::routing::post(answer)).with_state(b.clone());
        b.0.lock().unwrap().address = format!("http://{}", listen(r));
        b
    }

    pub fn key(&self) -> Arc<dyn excalipanel_service::crypt::KeyService> {
        use excalipanel_service::crypt::{Token, Transit};
        let at = format!("{}/transit/excalipanel", self.0.lock().unwrap().address);
        Arc::new(Transit::new(&at, Token::Given(TOKEN.to_string().into()), None).unwrap())
    }

    pub fn rotate(&self) {
        self.0.lock().unwrap().newest += 1;
    }

    /// Has only the newest version open anything.
    pub fn retire(&self) {
        let mut s = self.0.lock().unwrap();
        s.oldest = s.newest;
    }

    pub fn says(&self, status: Option<u16>) {
        self.0.lock().unwrap().says = status;
    }
}

/// It isn't encrypted here, only told apart by its version.
async fn answer(State(b): State<Bao>, Path((mount, what, name)): Path<(String, String, String)>, h: HeaderMap, axum::Json(v): axum::Json<Value>) -> impl IntoResponse {
    let mut s = b.0.lock().unwrap();
    s.asked.push(what.clone());
    let no = |n: u16, why: &str| (StatusCode::from_u16(n).unwrap(), axum::Json(json!({ "errors": [why] })));
    if let Some(n) = s.says {
        return no(n, if n == 503 { "Vault is sealed" } else { "permission denied" });
    }
    if h.get("x-vault-token").and_then(|t| t.to_str().ok()) != Some(TOKEN) || (mount.as_str(), name.as_str()) != ("transit", "excalipanel") && mount != "auth" {
        return no(403, "permission denied");
    }
    let wrapped = |n: usize, plain: &str| format!("vault:v{n}:{}", plain.chars().rev().collect::<String>());
    let open = |c: &str| {
        let (n, c) = c.strip_prefix("vault:v")?.split_once(':')?;
        n.parse::<usize>().ok().filter(|n| (s.oldest..=s.newest).contains(n))?;
        Some(c.chars().rev().collect::<String>())
    };
    let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
    let data = match what.as_str() {
        "encrypt" => {
            assert_eq!(B64.decode(text("plaintext")).unwrap().len(), 32);
            json!({ "ciphertext": wrapped(s.newest, &text("plaintext")) })
        }
        "decrypt" | "rewrap" => match open(&text("ciphertext")) {
            Some(p) if what == "decrypt" => json!({ "plaintext": p }),
            Some(p) => json!({ "ciphertext": wrapped(s.newest, &p) }),
            None => return no(400, "ciphertext or signature version is disallowed by policy (too old)"),
        },
        _ => json!({}),
    };
    (StatusCode::OK, axum::Json(json!({ "data": data })))
}

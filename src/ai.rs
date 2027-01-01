//! Text to diagram: the AI services, and what's asked of them.

use crate::lang::{self, fill_plain, plain, t};
use crate::mermaid::{self, Fault};
use crate::secret;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, channel};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Service {
    #[default]
    Claude,
    OpenAi,
    Gemini,
    /// Anything that understands OpenAI's requests, such as Ollama on this computer.
    Compatible,
}

impl Service {
    pub const ALL: [Service; 4] = [Service::Claude, Service::OpenAi, Service::Gemini, Service::Compatible];

    pub fn name(self) -> &'static str {
        match self {
            Service::Claude => "Claude (Anthropic)",
            Service::OpenAi => "ChatGPT (OpenAI)",
            Service::Gemini => "Gemini (Google)",
            Service::Compatible => t("app.other_service", "Other, compatible with OpenAI"),
        }
    }

    fn address(self) -> &'static str {
        match self {
            Service::Claude => "https://api.anthropic.com/v1",
            Service::OpenAi => "https://api.openai.com/v1",
            Service::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai",
            // Ollama's
            Service::Compatible => "http://localhost:11434/v1",
        }
    }

    /// The model to start with.
    fn model(self) -> &'static str {
        match self {
            Service::Claude => "claude-opus-5-6",
            Service::OpenAi => "gpt-6.3-astra",
            Service::Gemini => "gemini-3.8-flash",
            Service::Compatible => "",
        }
    }

    /// The one at an address. What isn't known is taken for something compatible.
    pub fn at(address: &str) -> Service {
        Service::ALL.into_iter().find(|s| s.address() == address.trim_end_matches('/')).unwrap_or(Service::Compatible)
    }

    /// Where keys are made.
    pub fn keys_page(self) -> Option<&'static str> {
        match self {
            Service::Claude => Some("https://platform.claude.com/settings/keys"),
            Service::OpenAi => Some("https://platform.openai.com/api-keys"),
            Service::Gemini => Some("https://aistudio.google.com/apikey"),
            Service::Compatible => None,
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub service: Service,
    models: BTreeMap<Service, String>,
    /// Encrypted.
    keys: BTreeMap<Service, String>,
    /// Of the compatible service.
    address: String,
    /// Keys in a page, which has nowhere safe for them. They're gone with it, unless somebody has the browser remember them.
    #[serde(skip)]
    pub(crate) here: BTreeMap<Service, String>,
}

/// All that's needed to ask a service.
#[derive(Clone)]
pub struct Access {
    pub service: Service,
    pub address: String,
    pub key: String,
    pub model: String,
}

impl Settings {
    pub fn model(&self) -> &str {
        self.models.get(&self.service).map_or(self.service.model(), |m| m)
    }

    pub fn set_model(&mut self, model: &str) {
        self.models.insert(self.service, model.trim().into());
    }

    pub fn has_key(&self) -> bool {
        self.keys.contains_key(&self.service) || self.here.contains_key(&self.service)
    }

    /// Gives whether it worked. An empty key removes what's there.
    pub fn set_key(&mut self, key: &str) -> bool {
        let key = key.trim();
        if key.is_empty() {
            self.keys.remove(&self.service);
            self.here.remove(&self.service);
            return true;
        }
        if crate::IN_A_PAGE {
            self.here.insert(self.service, key.into());
            return true;
        }
        secret::lock(key).map(|k| self.keys.insert(self.service, k)).is_some()
    }

    pub fn address(&self) -> &str {
        self.address_of(self.service)
    }

    pub(crate) fn address_of(&self, s: Service) -> &str {
        match s {
            Service::Compatible if !self.address.is_empty() => &self.address,
            s => s.address(),
        }
    }

    pub fn set_address(&mut self, address: &str) {
        // with what's at its end, as it may still be being typed
        self.address = address.trim().into();
    }

    /// The same in a page. What was typed as a key was for the service at the address before, so it doesn't go to another one. Gives whether it's gone.
    pub(crate) fn move_to(&mut self, address: &str) -> bool {
        let was = origin(self.address());
        self.set_address(address);
        was != origin(self.address()) && self.here.remove(&self.service).is_some()
    }

    /// Whether enough is filled in to ask for a diagram.
    pub fn is_ready(&self) -> bool {
        !self.model().is_empty() && (self.has_key() || self.service == Service::Compatible)
    }

    pub fn access(&self) -> Result<Access, String> {
        let key = match self.keys.get(&self.service) {
            Some(k) => secret::unlock(k).ok_or_else(|| {
                lang::system(plain("app.cant_decrypt", "Windows can't decrypt the saved key. Enter it again in the preferences."))
            })?,
            None => self.here.get(&self.service).cloned().unwrap_or_default(),
        };
        let address = self.address().trim_end_matches('/').to_string();
        if !key.is_empty() && !is_private(&address) {
            return Err(plain("app.unsafe", "The key would be sent unprotected. Use an address that starts with https://").into());
        }
        Ok(Access { service: self.service, address, key, model: self.model().into() })
    }
}

/// The beginning of an address, which is what a browser has to let a page ask: `https://api.example.com`. Nothing if it isn't one that can be used.
pub fn origin(address: &str) -> Option<String> {
    let (scheme, rest) = address.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?.to_ascii_lowercase();
    let (name, port) = host.split_once(':').map_or((&*host, None), |(n, p)| (n, Some(p)));
    let fine = !name.is_empty() && name.len() < 250 && name.split('.').all(|l| !l.is_empty() && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    let port_fine = port.is_none_or(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u16>().is_ok_and(|p| p > 0));
    (fine && port_fine && is_private(address) && matches!(scheme, "https" | "http")).then(|| format!("{scheme}://{host}"))
}

/// Nobody on the way can read what's sent there.
fn is_private(address: &str) -> bool {
    address.starts_with("https://") || is_here(address)
}

/// Whether an address is of this computer, so that what's sent there doesn't leave it.
pub fn is_here(address: &str) -> bool {
    let rest = address.strip_prefix("http://").or_else(|| address.strip_prefix("https://"));
    let Some(host) = rest.and_then(|r| r.split(['/', '?', '#', '\\']).next()) else { return false };
    // what's before an @ is a name to sign in with, and not the host
    let name = host.strip_prefix("[::1]").map_or_else(|| host.split(':').next().unwrap_or_default(), |_| "[::1]");
    !host.contains('@') && ["localhost", "127.0.0.1", "[::1]"].iter().any(|h| name.eq_ignore_ascii_case(h))
}

/// Does something slow on the side, and wakes the window when it's done. A page has no side, so there it's done at once: what's slow
/// because of a server goes by `shared::asking`.
pub fn aside<T: Send + 'static>(ctx: &egui::Context, work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    let language = lang::code();
    on_the_side(move || {
        lang::set(language);
        let _ = tx.send(work());
        ctx.request_repaint();
    });
    rx
}

pub(crate) fn on_the_side(work: impl FnOnce() + Send + 'static) {
    if cfg!(target_arch = "wasm32") {
        return work();
    }
    std::thread::spawn(work);
}

// ------------------------------------------------------------------ requests

/// Protected connections, with the certificates that the system trusts. In a browser it's the browser that looks after that.
#[cfg(not(target_arch = "wasm32"))]
pub fn tls() -> ureq::tls::TlsConfig {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let provider = if cfg!(windows) { TlsProvider::NativeTls } else { TlsProvider::Rustls };
    TlsConfig::builder().provider(provider).root_certs(RootCerts::PlatformVerifier).build()
}

/// Asks an address. One of this computer is reached directly, whatever proxy the system has.
#[cfg(not(target_arch = "wasm32"))]
fn agent(timeout: u64, here: bool) -> ureq::Agent {
    let config = ureq::Agent::config_builder();
    let config = if here { config.proxy(None) } else { config };
    let config = config.tls_config(tls());
    config
        .http_status_as_error(false)
        // the key goes nowhere else
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(timeout)))
        .build()
        .into()
}

pub fn unreachable(reason: String) -> String {
    fill_plain("app.unreachable", "The service can't be reached: {reason}", &[("reason", &reason)])
}

/// Why there's no answer.
struct Failure {
    /// Of HTTP, if it got that far.
    status: Option<u16>,
    text: String,
}

impl From<String> for Failure {
    fn from(text: String) -> Self {
        Failure { status: None, text }
    }
}

impl From<Failure> for String {
    fn from(f: Failure) -> Self {
        f.text
    }
}

/// Gives the status and the answer, or why there's none.
#[cfg(not(target_arch = "wasm32"))]
async fn answer_of(a: &Access, url: &str, headers: Vec<(&'static str, String)>, body: Option<&Value>) -> Result<(u16, String), Failure> {
    // an answer takes a while, a list doesn't
    let agent = agent(if body.is_some() { 300 } else { 20 }, is_here(&a.address));
    let answer = match body {
        Some(b) => headers.into_iter().fold(agent.post(url), |r, (k, v)| r.header(k, v)).send_json(b),
        None => headers.into_iter().fold(agent.get(url), |r, (k, v)| r.header(k, v)).call(),
    };
    let mut answer = answer.map_err(|e| match e {
        ureq::Error::Timeout(_) => plain("app.timeout", "The service took too long to answer").to_string(),
        e => unreachable(e.to_string()),
    })?;
    let text = answer.body_mut().read_to_string().map_err(|e| unreachable(e.to_string()))?;
    Ok((answer.status().as_u16(), text))
}

/// The same from a page, where the browser asks. It only does if the service lets pages do that.
#[cfg(target_arch = "wasm32")]
async fn answer_of(a: &Access, url: &str, headers: Vec<(&'static str, String)>, body: Option<&Value>) -> Result<(u16, String), Failure> {
    crate::web::ask(url, &headers, body.map(Value::to_string), 300).await.map_err(|why| {
        let here = if is_here(&a.address) { plain("arch.cors_here", " For a program on this computer, have it let this page ask it. For Ollama that's done with OLLAMA_ORIGINS.") } else { "" };
        Failure::from(match why {
            crate::web::NoAnswer::Late => plain("app.timeout", "The service took too long to answer").to_string(),
            crate::web::NoAnswer::Forbidden => format!("{}{here}", plain("arch.cors", "This service is there, but it doesn't let pages in a browser ask it. Nothing was done. Use the desktop app for it, or choose another service.")),
            crate::web::NoAnswer::Away(e) => unreachable(e),
        })
    })
}

async fn send(a: &Access, path: &str, body: Option<&Value>) -> Result<Value, Failure> {
    let url = format!("{}/{path}", a.address);
    let mut headers: Vec<(&'static str, String)> = vec![];
    if a.service == Service::Claude {
        headers.push(("x-api-key", a.key.clone()));
        headers.push(("anthropic-version", "2026-10-21".into()));
        if crate::IN_A_PAGE {
            // without it the service answers no page. The key is that of whoever uses the page
            headers.push(("anthropic-dangerous-direct-browser-access", "true".into()));
        }
    } else if !a.key.is_empty() {
        headers.push(("authorization", format!("Bearer {}", a.key)));
    }
    let (status, text) = answer_of(a, &url, headers, body).await?;
    let v: Value = serde_json::from_str(&text).unwrap_or_default();
    if (200..300).contains(&status) {
        return Ok(v);
    }
    // Google puts it in a list
    let said = [&v["error"]["message"], &v[0]["error"]["message"], &v["error"]].into_iter().find_map(Value::as_str);
    let said = said.map(|s| format!(": {}", told(a, s))).unwrap_or_default();
    let what = match status {
        401 | 403 => plain("app.bad_key", "The service didn't accept the key").into(),
        404 => plain("app.unknown_model", "The service doesn't know this model or address").into(),
        429 => plain("app.too_many", "Too many requests, or no credit left").into(),
        _ => fill_plain("app.error", "The service answered with error {number}", &[("number", &status.to_string())]),
    };
    Err(Failure { status: Some(status), text: what + &said })
}

/// What a service says, short enough to be shown. Some repeat the key that was wrong.
fn told(a: &Access, s: &str) -> String {
    let s = if a.key.is_empty() { s.to_string() } else { s.replace(&a.key, "(key)") };
    let short: String = s.chars().filter(|c| !c.is_control() || *c == '\n').take(300).collect();
    if short.len() < s.len() { short + "…" } else { short }
}

/// The models to choose from.
#[cfg(not(target_arch = "wasm32"))]
pub fn models(a: &Access) -> Result<Vec<String>, String> {
    crate::shared::now(listed(a))
}

pub async fn listed(a: &Access) -> Result<Vec<String>, String> {
    let v = send(a, if a.service == Service::Claude { "models?limit=100" } else { "models" }, None).await?;
    // those for other things than writing
    let other = [
        "embed", "tts", "audio", "image", "whisper", "dall-e", "moderation", "realtime", "transcribe", "sora", "veo", "imagen",
        "speech", "live", "lyria", "aqa",
    ];
    let ids = v["data"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str());
    let mut ids: Vec<String> = ids.map(|i| i.strip_prefix("models/").unwrap_or(i).to_string()).collect();
    if a.service != Service::Claude {
        ids.retain(|i| !other.iter().any(|o| i.contains(o)));
        ids.sort();
    }
    if ids.is_empty() { Err(plain("app.no_models", "The service lists no models").into()) } else { Ok(ids) }
}

const SYSTEM: &str = r##"You design diagrams for a hand-drawn style whiteboard. You answer with Mermaid code, which the whiteboard draws and arranges by itself.

Choose the kind that shows the subject best, unless the user names one:
- flowchart: processes, decisions, architecture, systems, hierarchies, plans, and anything that fits nothing else
- sequenceDiagram: who tells whom what, in which order
- classDiagram: types, their members and relations
- stateDiagram-v2: the states of one thing and what moves it between them
- erDiagram: data, tables and how they relate
- mindmap: topics, ideas and overviews
No other kinds can be drawn.

Make it worth looking at, not a bare outline:
- Think the subject through as an expert would, and show what a knowledgeable reader expects to see: the real steps, parts, decisions, results and what happens when things go wrong. A short request still deserves a full diagram, usually of 10 to 25 boxes. Keep it smaller when the subject is simple or the user asks for that. Don't pad it, and don't invent facts such as names or figures.
- Labels are specific and short, up to about 6 words: "Check stock level", not "Process". Say on arrows what passes or why, wherever that isn't plain. Every way out of a decision has a label.
- In flowcharts, give shapes a meaning: ([start or end]), [step], {decision?}, [(database)], [[subprocess]], ((event)). Put related boxes in a subgraph with a title when there are natural groups, layers or phases. Use -.-> for what's optional or happens in the background and ==> for the main path, sparingly.
- In flowcharts and state diagrams, colour boxes by their role with classDef and class, with the same role in the same colour. Use 3 to 5 of these: fill:#a5d8ff,stroke:#1971c2 (blue); fill:#b2f2bb,stroke:#2f9e44 (green, good results); fill:#ffec99,stroke:#f08c00 (yellow, decisions); fill:#ffc9c9,stroke:#e03131 (red, problems); fill:#d0bfff,stroke:#6741d9 (violet); fill:#99e9f2,stroke:#0c8599 (cyan, data).
- In sequence diagrams, use actor for people, activations with + and -, alt, opt and loop where they apply, and notes for what isn't obvious. In class and entity diagrams, give the important members or attributes with their types, and label the relations.
- Use flowchart TD, or LR for a pipeline or a timeline.

Write it so that it parses:
- Ids are plain words made of letters and digits, never "end". Put labels with punctuation or brackets in double quotes: A["Pay (by card)"].
- Break long labels with <br/>. No Markdown, HTML, icons, links or init lines.
- A title goes first, between lines of ---, as title: A few words.

Labels are in the language of the user's message. When the user asks for a change, answer with the whole diagram again, changed as asked and otherwise the same.

Answer with the Mermaid code only, in one ```mermaid block."##;

fn declined() -> &'static str {
    plain("app.declined", "The service declined to draw this")
}

fn cut_off() -> &'static str {
    plain("app.cut_off", "The service cut its answer off before the end. Try again, or choose another model.")
}

/// How long an answer can get, in tokens, with what a model thinks before it.
const ROOM: u32 = 16000;
/// For when that wasn't enough.
const SHORTER: &str = "(Your answer was cut off for its length. Think briefly, and draw at most 12 boxes, without colours.)";

pub fn not_a_diagram() -> String {
    plain("app.not_diagram", "The answer wasn't a diagram. Try again, or choose another model.").into()
}

/// What was said about a diagram: by the user, or by the service.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub by_user: bool,
    pub text: String,
}

/// Asks for a diagram in Mermaid. The last thing said is by the user.
#[cfg(not(target_arch = "wasm32"))]
pub fn diagram(a: &Access, said: &[Said]) -> Result<String, String> {
    crate::shared::now(drawn(a, said))
}

pub async fn drawn(a: &Access, said: &[Said]) -> Result<String, String> {
    let mut said = said.to_vec();
    let mut answer = ask(a, &said).await?;
    if answer.is_none()
        && let Some(last) = said.last_mut()
    {
        last.text = format!("{}\n\n{SHORTER}", last.text);
        answer = ask(a, &said).await?;
    }
    let answer = answer.ok_or_else(cut_off)?;
    let Some(reason) = fault(&answer) else { return Ok(answer) };
    // one more try, now that it's known what's wrong
    said.push(Said { by_user: false, text: answer.clone() });
    said.push(Said {
        by_user: true,
        text: format!("That can't be drawn: {reason}. Answer with the whole diagram again, with this and anything like it corrected."),
    });
    match ask(a, &said).await {
        Ok(Some(better)) if fault(&better).is_none() => Ok(better),
        // the user can still correct it by hand, if it's a diagram at all
        _ if matches!(mermaid::parse(&answer), Err(Fault::Line(..))) => Ok(answer),
        _ => Err(not_a_diagram()),
    }
}

fn fault(answer: &str) -> Option<String> {
    Some(match mermaid::parse(answer).err()? {
        Fault::Line(n, l) => format!("line {n} can't be read: {l}"),
        Fault::UnknownKind(k) => format!("it starts with \"{k}\", which isn't one of the kinds you can use"),
        Fault::Empty => "there's nothing in it".into(),
    })
}

/// Gives nothing if the answer was cut off.
async fn ask(a: &Access, said: &[Said]) -> Result<Option<String>, String> {
    // enough to go on with
    let mut recent = &said[said.len().saturating_sub(9)..];
    while recent.first().is_some_and(|s| !s.by_user) {
        recent = &recent[1..];
    }
    let Some(text) = answer(a, &Question { system: SYSTEM.into(), said: recent.to_vec(), picture: None }).await? else { return Ok(None) };
    let code = mermaid::find(&text);
    if code.is_empty() { Err(not_a_diagram()) } else { Ok(Some(code.into())) }
}

// ----------------------------------------------------------------- questions

/// Something to ask a service, whatever it's about.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    /// What it's told to do.
    pub system: String,
    pub said: Vec<Said>,
    /// Goes along with what was said last.
    pub picture: Option<Picture>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// Such as `image/png`.
    pub mime: String,
    /// In base64.
    pub data: String,
}

/// What's sent for a question, to the letter. Previews are made of this too, so that they can't differ from it.
pub fn request(a: &Access, q: &Question) -> Value {
    let claude = a.service == Service::Claude;
    let last = q.said.len().saturating_sub(1);
    let message = |(i, s): (usize, &Said)| {
        let role = if s.by_user { "user" } else { "assistant" };
        let content = match q.picture.as_ref().filter(|_| i == last) {
            None => json!(s.text),
            Some(p) if claude => json!([
                { "type": "image", "source": { "type": "base64", "media_type": p.mime, "data": p.data } },
                { "type": "text", "text": s.text },
            ]),
            Some(p) => json!([
                { "type": "image_url", "image_url": { "url": format!("data:{};base64,{}", p.mime, p.data) } },
                { "type": "text", "text": s.text },
            ]),
        };
        json!({ "role": role, "content": content })
    };
    let said = q.said.iter().enumerate().map(message);
    if claude {
        return json!({ "model": a.model, "max_tokens": ROOM, "system": q.system, "messages": said.collect::<Vec<_>>() });
    }
    let messages: Vec<Value> = std::iter::once(json!({ "role": "system", "content": q.system })).chain(said).collect();
    let mut body = json!({ "model": a.model, "messages": messages });
    // some allow very little unless they're told, while OpenAI and Google allow all there is
    if a.service == Service::Compatible {
        body["max_tokens"] = ROOM.into();
    }
    body
}

/// All texts that a request has, in their order: what it's told to do, and then what's said.
pub fn texts_of(request: &Value) -> Vec<String> {
    fn put(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) => out.push(s.clone()),
            Value::Array(l) => l.iter().for_each(|p| put(&p["text"], out)),
            _ => {}
        }
    }
    let mut out = vec![];
    put(&request["system"], &mut out);
    request["messages"].as_array().into_iter().flatten().for_each(|m| put(&m["content"], &mut out));
    out
}

/// Asks a question. Gives nothing if the answer was cut off.
pub async fn answer(a: &Access, q: &Question) -> Result<Option<String>, String> {
    let mut body = request(a, q);
    if a.service == Service::Claude {
        let v = send(a, "messages", Some(&body)).await?;
        match v["stop_reason"].as_str() {
            Some("refusal") => return Err(declined().into()),
            Some("max_tokens") => return Ok(None),
            _ => {}
        }
        let blocks = v["content"].as_array().into_iter().flatten();
        return Ok(Some(blocks.filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect()));
    }
    let mut v = send(a, "chat/completions", Some(&body)).await;
    // more than the model can do, or not known there
    if a.service == Service::Compatible && matches!(&v, Err(Failure { status: Some(400 | 413 | 422), .. })) {
        body.as_object_mut().expect("made above").remove("max_tokens");
        v = send(a, "chat/completions", Some(&body)).await;
    }
    let v = v?;
    let choice = &v["choices"][0];
    if choice["finish_reason"] == "length" {
        return Ok(None);
    }
    if let Some(r) = choice["message"]["refusal"].as_str() {
        return Err(format!("{}: {}", declined(), told(a, r)));
    }
    Ok(Some(choice["message"]["content"].as_str().unwrap_or_default().to_string()))
}

/// The same, for what can't be asked for in a shorter way.
#[cfg(not(target_arch = "wasm32"))]
pub fn whole_answer(a: &Access, q: &Question) -> Result<String, String> {
    crate::shared::now(asked(a, q))
}

pub async fn asked(a: &Access, q: &Question) -> Result<String, String> {
    answer(a, q).await?.ok_or_else(|| cut_off().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};

    /// A service that gives one answer. Gives its address, and what it was asked.
    fn service(status: &'static str, answer: Value) -> (String, std::thread::JoinHandle<(String, Value)>) {
        let (address, asked) = answers(vec![(status, answer)]);
        (address, std::thread::spawn(move || asked.join().unwrap().remove(0)))
    }

    /// The same, with an answer to each request.
    fn answers(all: Vec<(&'static str, Value)>) -> (String, std::thread::JoinHandle<Vec<(String, Value)>>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1", l.local_addr().unwrap());
        let answer_one = move |(status, answer): (&str, Value)| {
            let (mut s, _) = l.accept().unwrap();
            let mut r = BufReader::new(s.try_clone().unwrap());
            let (mut head, mut size) = (String::new(), 0);
            loop {
                let mut line = String::new();
                r.read_line(&mut line).unwrap();
                if line.trim().is_empty() {
                    break;
                }
                if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                    size = n.trim().parse().unwrap();
                }
                head += &line.to_lowercase();
            }
            let mut body = vec![0; size];
            r.read_exact(&mut body).unwrap();
            let answer = answer.to_string();
            write!(s, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}", answer.len()).unwrap();
            (head, serde_json::from_slice(&body).unwrap_or_default())
        };
        (address, std::thread::spawn(move || all.into_iter().map(answer_one).collect()))
    }

    fn access(service: Service, address: String) -> Access {
        Access { service, address, key: "secret".into(), model: "some-model".into() }
    }

    const DIAGRAM: &str = "flowchart LR\n  A([One]) --> B[Two]";

    fn user(text: &str) -> Vec<Said> {
        vec![Said { by_user: true, text: text.into() }]
    }

    #[test]
    fn claude_is_asked_its_way() {
        let (at, asked) = service("200 OK", json!({ "stop_reason": "end_turn", "content": [
            { "type": "thinking", "thinking": "" }, { "type": "text", "text": format!("```mermaid\n{DIAGRAM}\n```") }] }));
        let mut said = user("one then two");
        said.push(Said { by_user: false, text: DIAGRAM.into() });
        said.extend(user("shorter"));
        assert_eq!(diagram(&access(Service::Claude, at), &said).unwrap(), DIAGRAM);
        let (head, body) = asked.join().unwrap();
        assert!(head.starts_with("post /v1/messages ") && head.contains("x-api-key: secret") && head.contains("anthropic-version: 2026-10-21"));
        assert_eq!(body["messages"], json!([{ "role": "user", "content": "one then two" }, { "role": "assistant", "content": DIAGRAM },
            { "role": "user", "content": "shorter" }]));
        assert!(body["system"].as_str().unwrap().contains("sequenceDiagram"));
        let (at, _) = service("200 OK", json!({ "stop_reason": "refusal", "content": [] }));
        assert!(diagram(&access(Service::Claude, at), &user("x")).unwrap_err().contains("declined"));
    }

    #[test]
    fn the_others_are_asked_like_openai() {
        let wrapped = format!("<think>{{hm}}</think>Here it is:\n```mermaid\n{DIAGRAM}\n```");
        let (at, asked) = service("200 OK", json!({ "choices": [{ "finish_reason": "stop", "message": { "content": wrapped } }] }));
        assert_eq!(diagram(&access(Service::Compatible, at), &user("one then two")).unwrap(), DIAGRAM);
        let (head, body) = asked.join().unwrap();
        assert!(head.starts_with("post /v1/chat/completions ") && head.contains("authorization: bearer secret"));
        assert_eq!((&body["model"], &body["messages"][0]["role"]), (&json!("some-model"), &json!("system")));
        let (at, _) = service("200 OK", json!({ "choices": [{ "message": { "content": "I can't {" } }] }));
        assert!(diagram(&access(Service::OpenAi, at), &user("x")).is_err());
        // what's nearly right can be corrected by hand
        let nearly = "flowchart LR\nA --> [B";
        let (at, _) = service("200 OK", json!({ "choices": [{ "message": { "content": nearly } }] }));
        assert_eq!(diagram(&access(Service::OpenAi, at), &user("x")).unwrap(), nearly);
    }

    #[test]
    fn answers_get_enough_room() {
        let done = || ("200 OK", json!({ "choices": [{ "finish_reason": "stop", "message": { "content": DIAGRAM } }] }));
        let cut = || ("200 OK", json!({ "choices": [{ "finish_reason": "length", "message": { "content": "" } }] }));
        // a smaller one is asked for by itself
        let (at, asked) = answers(vec![cut(), done()]);
        assert_eq!(diagram(&access(Service::Compatible, at), &user("tea")).unwrap(), DIAGRAM);
        let asked = asked.join().unwrap();
        assert!(asked.iter().all(|(_, b)| b["max_tokens"] == ROOM));
        assert_eq!(asked[0].1["messages"][1]["content"], "tea");
        assert_eq!(asked[1].1["messages"][1]["content"], format!("tea\n\n{SHORTER}"));
        // once
        let (at, _) = answers(vec![cut(), cut()]);
        assert_eq!(diagram(&access(Service::Compatible, at), &user("tea")).unwrap_err(), cut_off());
        let cut = || ("200 OK", json!({ "stop_reason": "max_tokens", "content": [] }));
        let (at, _) = answers(vec![cut(), cut()]);
        assert_eq!(diagram(&access(Service::Claude, at), &user("tea")).unwrap_err(), cut_off());
        // some don't take that much, or don't know of it
        let (at, asked) = answers(vec![("400 Bad Request", json!({ "error": { "message": "max_tokens" } })), done()]);
        assert_eq!(diagram(&access(Service::Compatible, at), &user("tea")).unwrap(), DIAGRAM);
        assert!(asked.join().unwrap()[1].1["max_tokens"].is_null());
        // these refuse it, and have no need of it
        let (at, asked) = answers(vec![done()]);
        assert_eq!(diagram(&access(Service::OpenAi, at), &user("tea")).unwrap(), DIAGRAM);
        assert!(asked.join().unwrap()[0].1["max_tokens"].is_null());
    }

    /// What it's told to write can be read.
    #[test]
    fn the_shapes_it_is_told_of_are_known() {
        for shape in ["([start or end])", "[step]", "{decision?}", "[(database)]", "[[subprocess]]", "((event))", "[\"Pay (by card)\"]"] {
            assert!(SYSTEM.contains(shape) && mermaid::parse(&format!("flowchart TD\nA{shape} -.-> B\nA ==> B")).is_ok(), "{shape}");
        }
    }

    #[test]
    fn errors_say_what_went_wrong() {
        let (at, _) = service("401 Unauthorized", json!({ "error": { "message": "invalid x-api-key" } }));
        let e = diagram(&access(Service::Claude, at), &user("x")).unwrap_err();
        assert_eq!(e, "The service didn't accept the key: invalid x-api-key");
        let e = diagram(&access(Service::OpenAi, "http://127.0.0.1:9/v1".into()), &user("x")).unwrap_err();
        assert!(e.starts_with("The service can't be reached"), "{e}");
    }

    /// Nothing that's shown or logged has the key, whatever the service says.
    #[test]
    fn a_key_isnt_repeated() {
        let (at, _) = service("401 Unauthorized", json!({ "error": { "message": "Incorrect API key provided: secret. See our page" } }));
        let e = diagram(&access(Service::OpenAi, at), &user("x")).unwrap_err();
        assert!(!e.contains("secret") && e.contains("(key)"), "{e}");
    }

    #[test]
    fn addresses_of_this_computer_are_told_apart() {
        for a in ["http://localhost:11434/v1", "http://127.0.0.1", "https://LOCALHOST/v1", "http://[::1]:8080/v1"] {
            assert!(is_here(a), "{a}");
        }
        let others = [
            "http://localhost.example.com", "http://localhost@example.com/v1", "http://localhost:1@example.com/v1", "http://127.0.0.1.example.com",
            "https://example.com/localhost", "ftp://localhost", "localhost", "http://10.0.0.1/v1", "http://example.com\\@localhost/",
        ];
        for a in others {
            assert!(!is_here(a), "{a}");
        }
        assert!(!is_private("http://localhost:1@example.com/v1"));
    }

    /// Pictures go along in the way that each service wants, and the preview has the words of what's sent.
    #[test]
    fn questions_are_sent_as_they_are_shown() {
        let q = Question {
            system: "Read it.".into(),
            said: user("What's on it?"),
            picture: Some(Picture { mime: "image/png".into(), data: "AAAA".into() }),
        };
        for s in Service::ALL {
            let (at, asked) = service("200 OK", match s {
                Service::Claude => json!({ "stop_reason": "end_turn", "content": [{ "type": "text", "text": "A map" }] }),
                _ => json!({ "choices": [{ "finish_reason": "stop", "message": { "content": "A map" } }] }),
            });
            let a = access(s, at);
            assert_eq!(whole_answer(&a, &q).unwrap(), "A map");
            let sent = asked.join().unwrap().1;
            assert_eq!(sent, request(&a, &q));
            assert_eq!(texts_of(&sent), ["Read it.", "What's on it?"]);
            let content = &sent["messages"].as_array().unwrap().last().unwrap()["content"][0];
            let data = if s == Service::Claude { &content["source"]["data"] } else { &content["image_url"]["url"] };
            assert!(data.as_str().unwrap().ends_with("AAAA"), "{sent}");
            assert!(!sent.to_string().contains("secret"));
        }
    }

    /// What a browser is told that a page may ask is never more than one address.
    #[test]
    fn only_plain_addresses_have_an_origin() {
        assert_eq!(origin("https://api.openai.com/v1").as_deref(), Some("https://api.openai.com"));
        assert_eq!(origin("http://localhost:11434/v1").as_deref(), Some("http://localhost:11434"));
        for bad in ["http://example.com/v1", "https://*.example.com", "https://a.example.com;script-src *", "https://a.example.com evil.example", "https://u@a.example.com", "https://a.example.com:99999", "*", "https:", "data://x", "https://a..b"] {
            assert_eq!(origin(bad), None, "{bad}");
        }
        assert!(Service::ALL.into_iter().all(|s| origin(s.address()).is_some()));
    }

    /// A key that somebody gave a page for one service isn't sent to another one.
    #[test]
    fn a_key_stays_with_its_address() {
        let mut s = Settings { service: Service::Compatible, address: "https://a.example.com/v1".into(), ..Default::default() };
        s.here.insert(Service::Compatible, "k".into());
        assert!(!s.move_to("https://a.example.com/v2") && s.has_key());
        assert!(s.move_to("https://a.example.co") && !s.has_key());
        assert!(!s.move_to("https://a.example.com/v1") && !s.has_key());
    }

    #[test]
    fn models_are_listed() {
        let list = json!({ "data": [{ "id": "models/gemini-3.8-flash" }, { "id": "models/gemini-embedding-2" }, { "id": "a-model" }] });
        let (at, asked) = service("200 OK", list);
        assert_eq!(models(&access(Service::Gemini, at)).unwrap(), ["a-model", "gemini-3.8-flash"]);
        assert!(asked.join().unwrap().0.starts_with("get /v1/models "));
    }

    /// Reaches the real services with a key that's no good. Needs the internet, so only when asked to.
    #[test]
    #[ignore]
    fn the_real_services_are_reached() {
        for service in [Service::Claude, Service::OpenAi, Service::Gemini] {
            let mut a = access(service, service.address().into());
            a.model = service.model().into();
            for e in [models(&a).unwrap_err(), diagram(&a, &user("a test")).unwrap_err()] {
                println!("{service:?}: {e}");
                assert!(!e.contains("can't be reached") && !e.contains("doesn't know"), "{e}");
            }
        }
    }

    #[test]
    fn keys_are_kept_apart_and_only_sent_safely() {
        let mut s = Settings::default();
        assert!(!s.is_ready());
        assert!(s.set_key(" sk-1 ") && s.is_ready());
        s.service = Service::Compatible;
        s.set_model("llama");
        assert!(s.is_ready() && s.access().unwrap().key.is_empty());
        s.set_address("http://example.com/v1/");
        assert_eq!(s.access().unwrap().address, "http://example.com/v1");
        assert!(s.set_key("sk-2") && s.access().is_err());
        s.set_address("http://localhost.example.com/v1");
        assert!(s.access().is_err());
        s.set_address("https://example.com/v1");
        assert_eq!(s.access().unwrap().key, "sk-2");
        let saved = serde_json::to_string(&s).unwrap();
        assert!(!saved.contains("sk-1") && !saved.contains("sk-2"));
        let mut s: Settings = serde_json::from_str(&saved).unwrap();
        s.service = Service::Claude;
        assert_eq!(s.access().unwrap().key, "sk-1");
        assert!(s.set_key("") && !s.has_key());
    }
}

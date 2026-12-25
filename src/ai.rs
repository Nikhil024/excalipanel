//! Text to diagram: the AI services, and what's asked of them.

use crate::lang::{self, fill_plain, plain, t};
use crate::secret;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, channel};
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
        self.keys.contains_key(&self.service)
    }

    /// Gives whether it worked. An empty key removes what's there.
    pub fn set_key(&mut self, key: &str) -> bool {
        let key = key.trim();
        if key.is_empty() {
            self.keys.remove(&self.service);
            return true;
        }
        secret::lock(key).map(|k| self.keys.insert(self.service, k)).is_some()
    }

    pub fn address(&self) -> &str {
        match self.service {
            Service::Compatible if !self.address.is_empty() => &self.address,
            s => s.address(),
        }
    }

    pub fn set_address(&mut self, address: &str) {
        self.address = address.trim().trim_end_matches('/').into();
    }

    /// Whether enough is filled in to ask for a diagram.
    pub fn is_ready(&self) -> bool {
        !self.model().is_empty() && (self.has_key() || self.service == Service::Compatible)
    }

    pub fn access(&self) -> Result<Access, String> {
        let key = match self.keys.get(&self.service) {
            Some(k) => secret::unlock(k).ok_or_else(|| {
                plain("app.cant_decrypt", "Windows can't decrypt the saved key. Enter it again in the preferences.")
            })?,
            None => String::new(),
        };
        let address = self.address().to_string();
        if !key.is_empty() && !is_private(&address) {
            return Err(plain("app.unsafe", "The key would be sent unprotected. Use an address that starts with https://").into());
        }
        Ok(Access { service: self.service, address, key, model: self.model().into() })
    }
}

/// Nobody on the way can read what's sent there.
fn is_private(address: &str) -> bool {
    let host = address.strip_prefix("http://").and_then(|r| r.split(['/', ':']).next());
    address.starts_with("https://") || matches!(host, Some("localhost" | "127.0.0.1"))
}

/// Does something slow on the side, and wakes the window when it's done.
pub fn aside<T: Send + 'static>(ctx: &egui::Context, work: impl FnOnce() -> T + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    let ctx = ctx.clone();
    let language = lang::code();
    std::thread::spawn(move || {
        lang::set(language);
        let _ = tx.send(work());
        ctx.request_repaint();
    });
    rx
}

// ------------------------------------------------------------------ requests

fn agent(timeout: u64) -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .tls_config(tls)
        .http_status_as_error(false)
        // the key goes nowhere else
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(timeout)))
        .build()
        .into()
}

fn unreachable(reason: String) -> String {
    fill_plain("app.unreachable", "The service can't be reached: {reason}", &[("reason", &reason)])
}

fn send(a: &Access, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let url = format!("{}/{path}", a.address);
    let mut headers: Vec<(&str, String)> = vec![];
    if a.service == Service::Claude {
        headers.push(("x-api-key", a.key.clone()));
        headers.push(("anthropic-version", "2026-10-21".into()));
    } else if !a.key.is_empty() {
        headers.push(("authorization", format!("Bearer {}", a.key)));
    }
    // an answer takes a while, a list doesn't
    let agent = agent(if body.is_some() { 300 } else { 20 });
    let answer = match body {
        Some(b) => headers.into_iter().fold(agent.post(&url), |r, (k, v)| r.header(k, v)).send_json(b),
        None => headers.into_iter().fold(agent.get(&url), |r, (k, v)| r.header(k, v)).call(),
    };
    let mut answer = answer.map_err(|e| match e {
        ureq::Error::Timeout(_) => plain("app.timeout", "The service took too long to answer").to_string(),
        e => unreachable(e.to_string()),
    })?;
    let status = answer.status().as_u16();
    let text = answer.body_mut().read_to_string().map_err(|e| unreachable(e.to_string()))?;
    let v: Value = serde_json::from_str(&text).unwrap_or_default();
    if (200..300).contains(&status) {
        return Ok(v);
    }
    // Google puts it in a list
    let said = [&v["error"]["message"], &v[0]["error"]["message"], &v["error"]].into_iter().find_map(Value::as_str);
    let said = said.map(|s| format!(": {}", s.chars().take(300).collect::<String>())).unwrap_or_default();
    let what = match status {
        401 | 403 => plain("app.bad_key", "The service didn't accept the key").into(),
        404 => plain("app.unknown_model", "The service doesn't know this model or address").into(),
        429 => plain("app.too_many", "Too many requests, or no credit left").into(),
        _ => fill_plain("app.error", "The service answered with error {number}", &[("number", &status.to_string())]),
    };
    Err(what + &said)
}

/// The models to choose from.
pub fn models(a: &Access) -> Result<Vec<String>, String> {
    let v = send(a, if a.service == Service::Claude { "models?limit=100" } else { "models" }, None)?;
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

/// What a diagram is made of. Everything is required, as services are more reliable that way.
fn schema() -> Value {
    let object = |properties: Value| {
        let required: Vec<&String> = properties.as_object().expect("an object").keys().collect();
        json!({ "type": "object", "required": required, "properties": properties, "additionalProperties": false })
    };
    let text = |about: &str| json!({ "type": "string", "description": about });
    object(json!({
        "title": text("A few words above the diagram, or empty"),
        "direction": { "type": "string", "enum": ["down", "right", "up", "left"], "description": "Where the arrows lead" },
        "nodes": { "type": "array", "minItems": 1, "items": object(json!({
            "id": text("Short and unique"),
            "label": text("What's written in it, a few words"),
            "shape": { "type": "string", "enum": ["rectangle", "diamond", "ellipse"], "description": "rectangle as a rule, diamond for decisions, ellipse for the start and the end" },
            "background_color": text("Empty for none, or one of #a5d8ff #b2f2bb #ffec99 #ffc9c9 #d0bfff"),
        })) },
        "edges": { "type": "array", "items": object(json!({
            "from": text("The id of a node"),
            "to": text("The id of a node"),
            "label": text("Usually empty; the answer, after a decision"),
        })) },
    }))
}

const SYSTEM: &str = "You turn a description into a diagram of boxes and arrows, for a hand-drawn style whiteboard that arranges it by itself. \
Include what the description names and what's plainly part of it, without padding. \
Labels are short, and in the language of the description. Use colours to tell groups or roles apart, or not at all.";

fn declined() -> &'static str {
    plain("app.declined", "The service declined to draw this")
}

fn too_big() -> &'static str {
    plain("app.too_big", "The diagram got too big. Ask for a smaller one.")
}

pub fn not_a_diagram() -> String {
    plain("app.not_diagram", "The answer wasn't a diagram. Try again, or choose another model.").into()
}

/// Asks for a diagram, as arguments for `create_diagram`.
pub fn diagram(a: &Access, description: &str) -> Result<Value, String> {
    let text = if a.service == Service::Claude {
        let v = send(a, "messages", Some(&json!({
            "model": a.model,
            "max_tokens": 16000,
            "system": SYSTEM,
            "messages": [{ "role": "user", "content": description }],
            "output_config": { "format": { "type": "json_schema", "schema": schema() } },
        })))?;
        match v["stop_reason"].as_str() {
            Some("refusal") => return Err(declined().into()),
            Some("max_tokens") => return Err(too_big().into()),
            Some("schema_enforcement_failed") => return Err(not_a_diagram()),
            _ => {}
        }
        let blocks = v["content"].as_array().into_iter().flatten();
        blocks.filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect::<String>()
    } else {
        // not all of these services can be held to a schema, so it's asked for in words
        let system = format!("{SYSTEM}\nAnswer with nothing but JSON that fits this schema:\n{}", schema());
        let v = send(a, "chat/completions", Some(&json!({
            "model": a.model,
            "messages": [{ "role": "system", "content": system }, { "role": "user", "content": description }],
        })))?;
        let choice = &v["choices"][0];
        if choice["finish_reason"] == "length" {
            return Err(too_big().into());
        }
        if let Some(r) = choice["message"]["refusal"].as_str() {
            return Err(format!("{}: {r}", declined()));
        }
        choice["message"]["content"].as_str().unwrap_or_default().to_string()
    };
    read(&text).ok_or_else(not_a_diagram)
}

/// Finds the diagram in an answer, and leaves out what isn't known or is empty.
fn read(text: &str) -> Option<Value> {
    // some put it in a code block, or think aloud first
    let text = text.rsplit("</think>").next()?;
    let v: Value = serde_json::from_str(text.get(text.find('{')?..=text.rfind('}')?)?).ok()?;
    let schema = schema();
    let tidy = |v: &Value, known: &Value| -> Map<String, Value> {
        let o = v.as_object().into_iter().flatten();
        let o = o.filter(|(k, v)| match known[k.as_str()]["enum"].as_array() {
            Some(allowed) => allowed.contains(v),
            None => known.get(k.as_str()).is_some() && !v.is_null() && v.as_str() != Some(""),
        });
        o.map(|(k, v)| (k.clone(), v.clone())).collect()
    };
    let mut out = tidy(&v, &schema["properties"]);
    for list in ["nodes", "edges"] {
        let known = &schema["properties"][list]["items"]["properties"];
        let items = v[list].as_array().into_iter().flatten().map(|i| Value::Object(tidy(i, known))).collect();
        out.insert(list.into(), Value::Array(items));
    }
    let any = !out["nodes"].as_array()?.is_empty();
    any.then_some(Value::Object(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Read, Write};

    /// A service that gives one answer. Gives its address, and what it was asked.
    fn service(status: &'static str, answer: Value) -> (String, std::thread::JoinHandle<(String, Value)>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1", l.local_addr().unwrap());
        let asked = std::thread::spawn(move || {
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
        });
        (address, asked)
    }

    fn access(service: Service, address: String) -> Access {
        Access { service, address, key: "secret".into(), model: "some-model".into() }
    }

    const DIAGRAM: &str = r##"{"title":"","direction":"right","nodes":[{"id":"a","label":"One","shape":"ellipse","background_color":"#a5d8ff"},
        {"id":"b","label":"Two","shape":"cloud","background_color":""}],"edges":[{"from":"a","to":"b","label":""}]}"##;

    fn expected() -> Value {
        json!({ "direction": "right",
            "nodes": [{ "id": "a", "label": "One", "shape": "ellipse", "background_color": "#a5d8ff" }, { "id": "b", "label": "Two" }],
            "edges": [{ "from": "a", "to": "b" }] })
    }

    #[test]
    fn claude_is_asked_its_way() {
        let (at, asked) = service("200 OK", json!({ "stop_reason": "end_turn", "content": [
            { "type": "thinking", "thinking": "" }, { "type": "text", "text": DIAGRAM }] }));
        assert_eq!(diagram(&access(Service::Claude, at), "one then two").unwrap(), expected());
        let (head, body) = asked.join().unwrap();
        assert!(head.starts_with("post /v1/messages ") && head.contains("x-api-key: secret") && head.contains("anthropic-version: 2026-10-21"));
        assert_eq!(body["messages"][0]["content"], "one then two");
        assert_eq!(body["output_config"]["format"]["schema"]["additionalProperties"], false);
        let (at, _) = service("200 OK", json!({ "stop_reason": "refusal", "content": [] }));
        assert!(diagram(&access(Service::Claude, at), "x").unwrap_err().contains("declined"));
    }

    #[test]
    fn the_others_are_asked_like_openai() {
        let wrapped = format!("<think>{{hm}}</think>Here it is:\n```json\n{DIAGRAM}\n```");
        let (at, asked) = service("200 OK", json!({ "choices": [{ "finish_reason": "stop", "message": { "content": wrapped } }] }));
        assert_eq!(diagram(&access(Service::Compatible, at), "one then two").unwrap(), expected());
        let (head, body) = asked.join().unwrap();
        assert!(head.starts_with("post /v1/chat/completions ") && head.contains("authorization: bearer secret"));
        assert_eq!(body["model"], "some-model");
        let (at, _) = service("200 OK", json!({ "choices": [{ "message": { "content": "I can't {" } }] }));
        assert!(diagram(&access(Service::OpenAi, at), "x").is_err());
    }

    #[test]
    fn errors_say_what_went_wrong() {
        let (at, _) = service("401 Unauthorized", json!({ "error": { "message": "invalid x-api-key" } }));
        let e = diagram(&access(Service::Claude, at), "x").unwrap_err();
        assert_eq!(e, "The service didn't accept the key: invalid x-api-key");
        let e = diagram(&access(Service::OpenAi, "http://127.0.0.1:9/v1".into()), "x").unwrap_err();
        assert!(e.starts_with("The service can't be reached"), "{e}");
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
            for e in [models(&a).unwrap_err(), diagram(&a, "a test").unwrap_err()] {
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

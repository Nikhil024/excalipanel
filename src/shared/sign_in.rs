//! Signing in with the browser, where people have their passwords and are signed in already. The app never sees a password: the
//! browser brings back a code that's good once, and only for this app.

use super::wire::{agent, now};
use super::{Account, Trouble, trouble};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How long somebody has for it.
const PATIENCE: Duration = Duration::from_secs(5 * 60);

fn secret() -> String {
    URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>())
}

fn escape(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Something that waits for the browser to come back.
pub struct Waiting {
    listener: TcpListener,
    state: String,
    verifier: String,
    server: String,
    /// The session that's there already. If somebody only signs in to one more organization with it, it stays the same one.
    pub had: Option<String>,
    /// Where the browser is to go.
    pub url: String,
    pub given_up: Arc<AtomicBool>,
}

impl Waiting {
    /// `other` lets somebody choose another account at the provider.
    pub fn begin(server: &str, other: bool) -> std::io::Result<Waiting> {
        // only this computer can reach it
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        let (state, verifier) = (secret(), secret());
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let device = std::fs::read_to_string("/etc/hostname").ok().or(std::env::var("COMPUTERNAME").ok()).map(|h| h.trim().to_string()).filter(|h| !h.is_empty());
        let device = device.map_or("Excalipanel".into(), |h| format!("Excalipanel on {h}"));
        let port = listener.local_addr()?.port();
        let url = format!("{server}/sign-in?app={port}&state={state}&challenge={challenge}&device={}{}", escape(&device), if other { "&other=1" } else { "" });
        Ok(Waiting { listener, state, verifier, server: server.into(), had: None, url, given_up: Arc::default() })
    }

    /// Waits for the browser, and fetches the session. For a thread of its own.
    pub fn finish(self) -> Result<Account, String> {
        let until = Instant::now() + PATIENCE;
        let code = loop {
            if self.given_up.load(Ordering::Relaxed) {
                return Err(String::new());
            }
            if Instant::now() > until {
                return Err("It took too long to sign in".into());
            }
            match self.listener.accept() {
                Ok((c, _)) => {
                    if let Some(code) = self.answer(c) {
                        break code;
                    }
                }
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        };
        self.fetch(&code).map_err(|e| e.to_string())
    }

    fn answer(&self, mut c: TcpStream) -> Option<String> {
        c.set_nonblocking(false).ok()?;
        c.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
        let mut line = String::new();
        BufReader::new(Read::by_ref(&mut c).take(8192)).read_line(&mut line).ok()?;
        let path = line.split(' ').nth(1)?.to_string();
        let get = |k: &str| path.split_once('?')?.1.split('&').find_map(|p| p.strip_prefix(k)?.strip_prefix('=')).map(str::to_string);
        // whatever else asks this port isn't what's waited for
        let code = get("code").filter(|_| path.starts_with("/signed-in?") && get("state").as_deref() == Some(&self.state));
        let (status, text) = if code.is_some() { ("200 OK", "You're signed in. You can close this page and go back to Excalipanel.") } else { ("404 Not Found", "There's nothing here.") };
        let page = format!("<!DOCTYPE html><meta charset=utf-8><title>Excalipanel</title><style>:root{{color-scheme:light dark}}body{{font:18px system-ui;margin:20vh auto;max-width:30rem;text-align:center}}</style><p>{text}");
        let _ = write!(c, "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}", page.len());
        code
    }

    fn fetch(&self, code: &str) -> Result<Account, Trouble> {
        let away = |e: ureq::Error| Trouble::Away(format!("The server can't be reached: {e}"));
        let body = json!({ "code": code, "verifier": self.verifier });
        let mut r = agent(Some(30), crate::ai::is_here(&self.server)).post(format!("{}/api/sessions/app", self.server));
        if let Some(t) = &self.had {
            r = r.header("authorization", format!("Bearer {t}"));
        }
        let mut a = r.send_json(&body).map_err(away)?;
        let (status, bytes) = (a.status().as_u16(), a.body_mut().read_to_vec().map_err(away)?);
        if status != 200 {
            return Err(trouble(status, &bytes));
        }
        let v: Value = serde_json::from_slice(&bytes).unwrap_or_default();
        let token = v["token"].as_str().ok_or_else(|| Trouble::Away("The server gave an answer that makes no sense".into()))?.to_string();
        let mut account = Account { server: self.server.clone(), token, ..Default::default() };
        let me = now(account.ask("GET", "/me", None))?;
        let text = |k: &str| me[k].as_str().unwrap_or_default().to_string();
        (account.user, account.name, account.email) = (text("user"), text("name"), text("email"));
        Ok(account)
    }
}

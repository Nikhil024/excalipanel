//! Requests to addresses that somebody else chose. They only ever go outside: not to this computer, not to others in its network, and not
//! to what tells the secrets of a cloud. Whoever runs the server can name exceptions.

use crate::error::{Error, Result};
use reqwest::{Client, Url, dns, redirect};
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

/// How long it may take to find an address, to get through, and all in all.
const FINDING: Duration = Duration::from_secs(5);
const CONNECTING: Duration = Duration::from_secs(5);
const ALL: Duration = Duration::from_secs(15);

/// Finds out which computers a name stands for.
pub trait Names: Send + Sync + std::fmt::Debug {
    fn find(&self, host: &str) -> std::io::Result<Vec<IpAddr>>;
}

/// As this computer looks up everything else.
#[derive(Debug)]
pub struct System;

impl Names for System {
    fn find(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        Ok((host, 0).to_socket_addrs()?.map(|a| a.ip()).collect())
    }
}

#[derive(Clone, Debug)]
pub struct Outside {
    /// Where it may also go inside of the network, and without encryption if it says so: `https://hooks.internal`, `http://localhost:9000`.
    pub inside: Vec<String>,
    pub names: Arc<dyn Names>,
}

impl Default for Outside {
    fn default() -> Self {
        Outside { inside: vec![], names: Arc::new(System) }
    }
}

/// Why nothing came of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The name isn't known, or it stands for something inside. Which one of the two isn't told, or it could be tried out what there is.
    NoAddress,
    NoConnection,
    TooSlow,
    /// It answered with something else than what was asked for.
    Answered,
}

impl Refused {
    pub fn word(self) -> &'static str {
        match self {
            Refused::NoAddress => "no-address",
            Refused::NoConnection => "no-connection",
            Refused::TooSlow => "too-slow",
            Refused::Answered => "answered",
        }
    }
}

/// The part of an address that says which server it is, such as `https://example.com`.
pub fn origin(url: &str) -> Option<String> {
    Url::parse(url).ok().filter(|u| matches!(u.scheme(), "https" | "http")).map(|u| u.origin().ascii_serialization())
}

pub use excalidraw_rs::shared::ask::is_outside;

/// Only gives what was looked at before, whatever the name is by now.
struct Known(Vec<SocketAddr>);

impl dns::Resolve for Known {
    fn resolve(&self, _: dns::Name) -> dns::Resolving {
        let all = self.0.clone();
        Box::pin(async move { Ok(Box::new(all.into_iter()) as dns::Addrs) })
    }
}

/// What was answered to something that was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply {
    pub status: u16,
    /// After how many seconds more can be sent, if that was said.
    pub again: Option<i64>,
}

/// What came back when something was asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub status: u16,
    /// What it says that it is, such as `text/html; charset=utf-8`.
    pub kind: String,
    /// Where it leads, if it only does that. It isn't followed by itself.
    pub to: String,
    pub body: Vec<u8>,
    /// Whether there was more than was wanted.
    pub cut: bool,
}

impl Outside {
    /// Reads the exceptions, with commas between.
    pub fn parse(s: &str) -> Option<Vec<String>> {
        s.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| origin(s).filter(|o| s.trim_end_matches('/').eq_ignore_ascii_case(o))).collect()
    }

    fn read(&self, url: &str) -> Result<(Url, bool)> {
        self.read_up_to(url, 2000)
    }

    fn read_up_to(&self, url: &str, most: usize) -> Result<(Url, bool)> {
        let bad = |m: &str| Err(Error::Bad(m.into()));
        let Ok(u) = Url::parse(url.trim()) else { return bad("The address can't be read. It's like https://hooks.example.com/changes.") };
        let excepted = self.inside.contains(&u.origin().ascii_serialization());
        if u.as_str().len() > most {
            return bad("The address is too long.");
        }
        if u.host_str().is_none_or(str::is_empty) || u.scheme() != "https" && !excepted {
            return bad("The address has to begin with https://.");
        }
        if !u.username().is_empty() || u.password().is_some() {
            return bad("There can't be a name or a password in the address. What's sent is signed, so it can be told by that.");
        }
        if u.fragment().is_some() {
            return bad("There can't be a # in the address.");
        }
        Ok((u, excepted))
    }

    /// The computers that an address stands for. If any of them is inside, it's none of them.
    async fn addresses(&self, u: &Url, excepted: bool) -> std::result::Result<Vec<SocketAddr>, Refused> {
        let port = u.port_or_known_default().ok_or(Refused::NoAddress)?;
        let host = u.host_str().unwrap_or_default().to_string();
        let ips = match host.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>() {
            Ok(ip) => vec![ip],
            Err(_) => {
                let names = self.names.clone();
                let found = tokio::time::timeout(FINDING, tokio::task::spawn_blocking(move || names.find(&host))).await;
                found.ok().and_then(|f| f.ok()).and_then(|f| f.ok()).unwrap_or_default()
            }
        };
        if ips.is_empty() || !excepted && !ips.iter().all(|ip| is_outside(*ip)) {
            return Err(Refused::NoAddress);
        }
        Ok(ips.into_iter().map(|ip| SocketAddr::new(ip, port)).collect())
    }

    /// Whether something could be sent there, as far as that can be told now. It's looked at again each time that something is.
    pub fn may_be(&self, url: &str) -> Result<Url> {
        let (u, excepted) = self.read(url)?;
        let handle = tokio::runtime::Handle::try_current().map_err(|e| Error::Broken(e.to_string()))?;
        handle.block_on(self.addresses(&u, excepted)).map_err(|_| Error::Bad(format!("{} isn't an address on the internet that can be reached from here.", u.host_str().unwrap_or_default())))?;
        Ok(u)
    }

    fn client(&self, known: Known, excepted: bool) -> std::result::Result<Client, Refused> {
        self.builder(known, excepted).build().map_err(|_| Refused::NoConnection)
    }

    fn builder(&self, known: Known, excepted: bool) -> reqwest::ClientBuilder {
        // it goes to the very addresses that were looked at. Asked anew, the name could stand for something else a moment later
        Client::builder().dns_resolver(Arc::new(known)).no_proxy().redirect(redirect::Policy::none()).https_only(!excepted).connect_timeout(CONNECTING).timeout(ALL).user_agent("Excalipanel")
    }

    /// Asks for a text and gives it with its status, whatever that is. `token` is shown to the other side, and `ca` has the certificates of whom to trust in
    /// place of those that everybody does, for a server that has one of its own making.
    pub async fn ask(&self, url: &str, token: Option<&str>, ca: Option<&str>, accept: &str, most: usize) -> std::result::Result<Page, Refused> {
        // a question is a part of it, with three letters for some of its signs
        let (u, excepted) = self.read_up_to(url, 16_000).map_err(|_| Refused::NoAddress)?;
        let known = Known(self.addresses(&u, excepted).await?);
        let mut b = self.builder(known, excepted);
        if let Some(ca) = ca {
            b = b.tls_built_in_root_certs(false);
            for c in reqwest::Certificate::from_pem_bundle(ca.as_bytes()).map_err(|_| Refused::NoConnection)? {
                b = b.add_root_certificate(c);
            }
        }
        let client = b.build().map_err(|_| Refused::NoConnection)?;
        let mut r = client.get(u).header("accept", accept);
        if let Some(t) = token {
            let mut v = reqwest::header::HeaderValue::from_str(&format!("Bearer {t}")).map_err(|_| Refused::NoConnection)?;
            v.set_sensitive(true);
            r = r.header("authorization", v);
        }
        let failed = |e: reqwest::Error| if e.is_timeout() { Refused::TooSlow } else { Refused::NoConnection };
        let mut a = r.send().await.map_err(failed)?;
        let text = |k: &str| a.headers().get(k).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
        let (status, kind, to) = (a.status().as_u16(), text("content-type"), text("location"));
        let mut body = vec![];
        while let Some(c) = a.chunk().await.map_err(failed)? {
            if body.len() + c.len() > most {
                return Ok(Page { status, kind, to, body, cut: true });
            }
            body.extend_from_slice(&c);
        }
        Ok(Page { status, kind, to, body, cut: false })
    }

    /// Loads a text that isn't longer than it may be.
    pub async fn get(&self, url: &str, most: usize) -> std::result::Result<String, Refused> {
        let (u, excepted) = self.read(url).map_err(|_| Refused::NoAddress)?;
        let client = self.client(Known(self.addresses(&u, excepted).await?), excepted)?;
        let failed = |e: reqwest::Error| if e.is_timeout() { Refused::TooSlow } else { Refused::NoConnection };
        let mut a = client.get(u).send().await.map_err(failed)?;
        if !a.status().is_success() {
            return Err(Refused::Answered);
        }
        let mut out = vec![];
        while let Some(c) = a.chunk().await.map_err(failed)? {
            if out.len() + c.len() > most {
                return Err(Refused::Answered);
            }
            out.extend_from_slice(&c);
        }
        String::from_utf8(out).map_err(|_| Refused::Answered)
    }

    /// Sends something, and gives the status of the answer. Nothing else of it is looked at, and nothing it leads to.
    pub async fn post(&self, url: &str, headers: [(&'static str, String); 3], body: String) -> std::result::Result<u16, Refused> {
        self.send(url, &headers, body).await.map(|r| r.status)
    }

    /// The same, with when more can be sent.
    pub async fn send(&self, url: &str, headers: &[(&'static str, String)], body: String) -> std::result::Result<Reply, Refused> {
        let (u, excepted) = self.read(url).map_err(|_| Refused::NoAddress)?;
        let client = self.client(Known(self.addresses(&u, excepted).await?), excepted)?;
        let r = headers.iter().fold(client.post(u), |r, (k, v)| r.header(*k, v)).header("content-type", "application/json").body(body);
        let a = r.send().await.map_err(|e| if e.is_timeout() { Refused::TooSlow } else { Refused::NoConnection })?;
        let again = a.headers().get("retry-after").and_then(|h| h.to_str().ok()?.trim().parse::<f64>().ok()).filter(|n| n.is_finite() && *n >= 0.0).map(|n| n.ceil().min(1e6) as i64);
        Ok(Reply { status: a.status().as_u16(), again })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_internet_is_outside() {
        for a in [
            "127.0.0.1", "127.8.8.8", "0.0.0.0", "10.0.0.1", "172.16.0.1", "172.31.255.255", "192.168.1.1", "100.64.0.1", "100.100.100.200", "169.254.169.254", "168.63.129.16", "192.0.0.192",
            "192.0.2.1", "198.18.0.1", "198.51.100.1", "203.0.113.1", "224.0.0.1", "239.255.255.250", "240.0.0.1", "255.255.255.255",
            "::", "::1", "::ffff:127.0.0.1", "::ffff:8.8.8.8", "::7f00:1", "64:ff9b::7f00:1", "64:ff9b:1::1", "fe80::1", "fec0::1", "fc00::1", "fd00:ec2::254", "fd12::1", "ff02::1", "100::1",
            "2001::1", "2001:db8::1", "2002:7f00:1::", "2002:a00:1::1", "3fff::1",
        ] {
            assert!(!is_outside(a.parse().unwrap()), "{a}");
        }
        for a in ["8.8.8.8", "1.1.1.1", "172.15.0.1", "172.32.0.1", "100.63.0.1", "100.128.0.1", "192.0.1.1", "223.255.255.255", "2606:4700::1111", "2001:4860:4860::8888", "2a00:1450::1"] {
            assert!(is_outside(a.parse().unwrap()), "{a}");
        }
    }

    #[test]
    fn exceptions_are_servers_and_nothing_else() {
        assert_eq!(Outside::parse("https://hooks.internal, http://localhost:9000/"), Some(vec!["https://hooks.internal".into(), "http://localhost:9000".into()]));
        for bad in ["hooks.internal", "https://a.b/path", "ftp://a.b", "https://u@a.b", "*"] {
            assert_eq!(Outside::parse(bad), None, "{bad}");
        }
    }
}

//! Requests to addresses that somebody else chose. They only ever go outside: not to this computer, not to others in its network, and not
//! to what tells the secrets of a cloud. Whoever runs the server can name exceptions.

use crate::error::{Error, Result};
use reqwest::{Client, Url, dns, redirect};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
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

/// Whether an address is one of the internet, that anybody can have. What isn't known to be one isn't.
pub fn is_outside(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(a) => outside_4(a),
        IpAddr::V6(a) => outside_6(a),
    }
}

fn outside_4(a: Ipv4Addr) -> bool {
    let [x, y, z, _] = a.octets();
    let inside = matches!((x, y, z),
        // this network, private ones, those of a provider, this computer, and link-local with what clouds tell about themselves
        (0 | 10 | 127, ..) | (100, 64..=127, _) | (169, 254, _) | (172, 16..=31, _) | (192, 168, _)
        // for protocols, documentation, and measuring
        | (192, 0, 0 | 2) | (192, 88, 99) | (198, 18 | 19, _) | (198, 51, 100) | (203, 0, 113)
        // multicast, reserved, and broadcast
        | (224..=255, ..));
    // what Azure has for its own computers looks like any other
    !inside && a != Ipv4Addr::new(168, 63, 129, 16)
}

fn outside_6(a: Ipv6Addr) -> bool {
    let s = a.segments();
    // only this part is given out. Outside of it are this computer, link-local, unique local, multicast, and IPv4 in other clothes
    (s[0] & 0xe000) == 0x2000
        // protocols and Teredo, documentation, and 6to4, which leads to whatever IPv4 address is in it
        && !(s[0] == 0x2001 && s[1] < 0x0200) && !(s[0] == 0x2001 && s[1] == 0x0db8) && s[0] != 0x2002 && !(s[0] == 0x3fff && s[1] < 0x1000)
}

/// Only gives what was looked at before, whatever the name is by now.
struct Known(Vec<SocketAddr>);

impl dns::Resolve for Known {
    fn resolve(&self, _: dns::Name) -> dns::Resolving {
        let all = self.0.clone();
        Box::pin(async move { Ok(Box::new(all.into_iter()) as dns::Addrs) })
    }
}

impl Outside {
    /// Reads the exceptions, with commas between.
    pub fn parse(s: &str) -> Option<Vec<String>> {
        s.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| origin(s).filter(|o| s.trim_end_matches('/').eq_ignore_ascii_case(o))).collect()
    }

    fn read(&self, url: &str) -> Result<(Url, bool)> {
        let bad = |m: &str| Err(Error::Bad(m.into()));
        let Ok(u) = Url::parse(url.trim()) else { return bad("The address can't be read. It's like https://hooks.example.com/changes.") };
        let excepted = self.inside.contains(&u.origin().ascii_serialization());
        if u.as_str().len() > 2000 {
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
        // it goes to the very addresses that were looked at. Asked anew, the name could stand for something else a moment later
        Client::builder().dns_resolver(Arc::new(known)).no_proxy().redirect(redirect::Policy::none()).https_only(!excepted).connect_timeout(CONNECTING).timeout(ALL).user_agent("Excalipanel")
            .build().map_err(|_| Refused::NoConnection)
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
        let (u, excepted) = self.read(url).map_err(|_| Refused::NoAddress)?;
        let client = self.client(Known(self.addresses(&u, excepted).await?), excepted)?;
        let r = headers.into_iter().fold(client.post(u), |r, (k, v)| r.header(k, v)).header("content-type", "application/json").body(body);
        r.send().await.map(|a| a.status().as_u16()).map_err(|e| if e.is_timeout() { Refused::TooSlow } else { Refused::NoConnection })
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

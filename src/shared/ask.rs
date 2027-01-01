//! Asking addresses that are written in a landscape, from a computer: the page of a technology, and what the tiles of dashboards are about. It's only ever
//! done because somebody pressed a button that says where. Anybody can have written the address, so nothing is sent along that says who asks, and nothing
//! that an answer leads to is followed by itself. A server has the same rules in `outside.rs`.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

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

/// What came back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub status: u16,
    pub kind: String,
    /// Where it leads, if it only does that.
    pub to: String,
    pub body: Vec<u8>,
    /// Whether there was more than was wanted.
    pub cut: bool,
}

#[cfg(not(target_arch = "wasm32"))]
mod here {
    use super::{Page, is_outside};
    use crate::lang::t;
    use std::io::Read;
    use std::time::Duration;
    use ureq::config::Config;
    use ureq::http::Uri;
    use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
    use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

    /// Only finds computers on the internet. It's asked by what connects, so a name can't stand for something else a moment later.
    #[derive(Debug)]
    struct Outside;

    impl Resolver for Outside {
        fn resolve(&self, uri: &Uri, config: &Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
            let all = DefaultResolver::default().resolve(uri, config, timeout)?;
            if all.iter().all(|a| is_outside(a.ip())) { Ok(all) } else { Err(ureq::Error::HostNotFound) }
        }
    }

    /// Asks for what's at an address. With `only_outside` it can't be one of the computer itself or of its network.
    pub fn page(url: &str, token: Option<&str>, accept: &str, most: usize, only_outside: bool) -> Result<Page, String> {
        let c = ureq::Agent::config_builder().tls_config(crate::ai::tls()).http_status_as_error(false).max_redirects(0).max_redirects_will_error(false).user_agent("Excalipanel")
            .timeout_connect(Some(Duration::from_secs(6))).timeout_global(Some(Duration::from_secs(15))).build();
        // behind a proxy it's that which looks up names, and it's inside itself
        let proxied = c.proxy().is_some() && !crate::ai::is_here(url);
        let host = crate::architecture::webpage::host(url).unwrap_or_default();
        let ip = host.rsplit_once(':').filter(|x| x.1.bytes().all(|b| b.is_ascii_digit())).map_or(host.as_str(), |x| x.0).trim_matches(['[', ']']).parse().ok();
        if only_outside && (ip.is_some_and(|i| !is_outside(i)) || crate::ai::is_here(url)) {
            return Err(t("ask.inside", "That address is in your own network, and not on the internet").into());
        }
        let agent = if only_outside && !proxied { ureq::Agent::with_parts(c, DefaultConnector::default(), Outside) } else { c.into() };
        let r = agent.get(url).header("accept", accept);
        let r = match token {
            Some(t) => r.header("authorization", format!("Bearer {t}")),
            None => r,
        };
        let mut r = r.call().map_err(|e| match e {
            ureq::Error::HostNotFound => t("ask.no_host", "There's no such address on the internet").to_string(),
            ureq::Error::Timeout(_) => t("ask.slow", "It takes too long to answer").into(),
            e => e.to_string().chars().take(200).collect(),
        })?;
        let text = |k: &str| r.headers().get(k).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
        let (status, kind, to) = (r.status().as_u16(), text("content-type"), text("location"));
        let mut body = vec![];
        r.body_mut().as_reader().take(most as u64 + 1).read_to_end(&mut body).map_err(|e| e.to_string())?;
        let cut = body.len() > most;
        body.truncate(most);
        Ok(Page { status, kind, to, body, cut })
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use here::page;

/// A browser doesn't let a page ask others, and that's as it should be.
#[cfg(target_arch = "wasm32")]
pub fn page(_: &str, _: Option<&str>, _: &str, _: usize, _: bool) -> Result<Page, String> {
    Err(crate::lang::t("ask.browser", "A browser can't ask other servers").into())
}

/// What a page on the web says about itself. A step to the same place by another name is taken, and any other is told instead.
pub fn said(url: &str, get: &dyn Fn(&str) -> Result<Page, String>) -> Result<crate::architecture::webpage::Said, String> {
    use crate::architecture::webpage;
    use crate::lang::{fill, t};
    let mut at = url.trim().to_string();
    for _ in 0..4 {
        let p = get(&at)?;
        match p.status {
            200..=299 if p.kind.is_empty() || p.kind.contains("html") => return Ok(webpage::read(&webpage::text_of(&p.body, &p.kind), &at)),
            200..=299 => return Err(t("ask.no_page", "That isn't a web page").into()),
            300..=399 => {
                let to = webpage::joined(&at, &p.to).ok_or_else(|| t("ask.leads_nowhere", "It leads somewhere else, and doesn't say where").to_string())?;
                if !webpage::is_same_place(&at, &to) || at.starts_with("https://") && !to.starts_with("https://") {
                    return Err(fill("ask.leads", "It leads to {to}. Put that in as the address if it's right", &[("to", &to)]));
                }
                at = to;
            }
            s => return Err(fill("ask.status", "It answered with {status}", &[("status", &s.to_string())])),
        }
    }
    Err(t("ask.round", "It leads around in circles").into())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::mpsc::channel;

    /// A server that answers by the path, and tells what it was asked.
    fn server(n: usize) -> (String, std::sync::mpsc::Receiver<String>) {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let (send, seen) = channel();
        std::thread::spawn(move || {
            for s in l.incoming().take(n) {
                let (mut s, mut b, mut n) = (s.unwrap(), [0u8; 4096], 0);
                while !b[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                    n += s.read(&mut b[n..]).unwrap();
                }
                let text = String::from_utf8_lossy(&b[..n]).into_owned();
                let path = text.split(' ').nth(1).unwrap_or_default().to_string();
                let (head, body) = match path.as_str() {
                    "/" => ("302 Found\r\nlocation: /home", String::new()),
                    "/home" => ("200 OK\r\ncontent-type: text/html", "<title>It works</title>".into()),
                    "/away" => ("302 Found\r\nlocation: https://elsewhere.example.com/", String::new()),
                    "/large" => ("200 OK\r\ncontent-type: text/html", "x".repeat(3000)),
                    _ => ("200 OK\r\ncontent-type: image/png", String::new()),
                };
                write!(s, "HTTP/1.1 {head}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).unwrap();
                let _ = send.send(text);
            }
        });
        (at, seen)
    }

    #[test]
    fn only_what_was_asked_for_is_asked() {
        let (at, seen) = server(5);
        let get = |u: &str| page(u, None, "text/html", 1000, false);
        assert_eq!(said(&at, &get).unwrap().title, "It works");
        assert!(said(&format!("{at}/away"), &get).unwrap_err().contains("https://elsewhere.example.com/"), "another host isn't asked");
        assert!(said(&format!("{at}/picture"), &get).is_err());
        let p = page(&format!("{at}/large"), Some("secret"), "text/html", 1000, false).unwrap();
        assert!(p.cut && p.body.len() == 1000);
        let all: Vec<String> = seen.try_iter().collect();
        assert!(all[..4].iter().all(|t| !t.to_lowercase().contains("authorization") && !t.to_lowercase().contains("cookie")));
        // and nothing inside at all if it's to be on the internet
        for inside in [at.as_str(), "http://localhost/", "http://192.168.1.1/", "http://[::1]/", "http://10.0.0.1:8080/", "http://169.254.169.254/latest/meta-data"] {
            assert!(page(inside, None, "*/*", 10, true).is_err(), "{inside}");
        }
        assert_eq!(seen.try_iter().count(), 0);
    }
}

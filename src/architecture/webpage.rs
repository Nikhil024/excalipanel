//! What a web page says about itself, to fill in a technology: its title, a description and a picture. Only the tags that are made for that are read, as
//! text. Nothing of a page is run or shown as it is, and nothing is fetched here.

use serde::{Deserialize, Serialize};

/// How much of a page is looked at. What's asked for is at its beginning.
pub const MOST_BYTES: usize = 1 << 20;
const MOST_TAGS: usize = 20_000;
const TITLE: usize = 100;
const ABOUT: usize = 500;

/// What a page says it is.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Said {
    pub title: String,
    pub description: String,
    /// The address of a picture, whole. Empty if there's none.
    pub picture: String,
}

fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}

/// The text of a page. It's UTF-8 unless it says that it's one of the older ones for western languages.
pub fn text_of(bytes: &[u8], kind: &str) -> String {
    let bytes = &bytes[..bytes.len().min(MOST_BYTES)];
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(2048)]).to_ascii_lowercase();
    let kind = kind.to_ascii_lowercase();
    let old = |s: &str| ["iso-8859-1", "windows-1252", "iso-8859-15"].iter().any(|c| s.contains(&format!("charset={c}")) || s.contains(&format!("charset=\"{c}")));
    if std::str::from_utf8(bytes).is_err() && (old(&kind) || !kind.contains("charset") && old(&head)) {
        return bytes.iter().map(|b| char::from(*b)).collect();
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// Puts letters in place of what stands for them, such as `&amp;` and `&#39;`.
fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.bytes().take(12).position(|b| b == b';');
        let c = end.and_then(|e| match &rest[1..e] {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some(' '),
            "ndash" => Some('–'),
            "mdash" => Some('—'),
            "hellip" => Some('…'),
            "rsquo" => Some('’'),
            "lsquo" => Some('‘'),
            "ldquo" => Some('“'),
            "rdquo" => Some('”'),
            "middot" => Some('·'),
            "copy" => Some('©'),
            "reg" => Some('®'),
            "trade" => Some('™'),
            n => n.strip_prefix(['#']).and_then(|n| match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok(),
                None => n.parse().ok(),
            }).and_then(char::from_u32),
        });
        match (c, end) {
            (Some(c), Some(e)) => {
                out.push(c);
                rest = &rest[e + 1..];
            }
            _ => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out + rest
}

/// One line without signs that nobody sees, and no longer than it's to be.
fn tidy(s: &str, most: usize) -> String {
    let s: String = plain(s).chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|c| !is_odd(*c)).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= most {
        return s;
    }
    let cut: String = s.chars().take(most - 1).collect();
    // not in the middle of a word, if there's an end of one near
    let at = cut.rfind(' ').filter(|i| *i > cut.len() * 3 / 4).unwrap_or(cut.len());
    format!("{}…", cut[..at].trim_end_matches([',', ';', ':', ' ']))
}

/// The names of a tag with what they are, from behind its own name. Gives where the tag ends, too.
fn names(b: &str, mut i: usize) -> (Vec<(String, String)>, usize) {
    let s = b.as_bytes();
    let mut out = vec![];
    loop {
        while i < s.len() && (is_space(s[i]) || s[i] == b'/') {
            i += 1;
        }
        if i >= s.len() || s[i] == b'>' {
            return (out, i + 1);
        }
        let from = i;
        while i < s.len() && !is_space(s[i]) && !matches!(s[i], b'=' | b'>' | b'/') {
            i += 1;
        }
        // one that begins with a sign that no name has
        i = i.max(from + 1);
        while !b.is_char_boundary(i) {
            i += 1;
        }
        let name = b[from..i].to_ascii_lowercase();
        let mut k = i;
        while k < s.len() && is_space(s[k]) {
            k += 1;
        }
        let mut value = "";
        if k < s.len() && s[k] == b'=' {
            k += 1;
            while k < s.len() && is_space(s[k]) {
                k += 1;
            }
            match s.get(k) {
                Some(q @ (b'"' | b'\'')) => {
                    let end = s[k + 1..].iter().position(|c| c == q).map_or(s.len(), |e| k + 1 + e);
                    value = &b[k + 1..end];
                    i = (end + 1).min(s.len());
                }
                _ => {
                    let end = s[k.min(s.len())..].iter().position(|c| is_space(*c) || *c == b'>').map_or(s.len(), |e| k + e);
                    value = &b[k.min(s.len())..end];
                    i = end;
                }
            }
        }
        if out.len() < 40 {
            out.push((name, value.to_string()));
        }
    }
}

/// Reads what a page says about itself. `address` is where it's from, as what's in it can be given from there.
pub fn read(html: &str, address: &str) -> Said {
    let mut title: Option<String> = None;
    let mut metas: Vec<(String, String)> = vec![];
    let mut icons: Vec<(u32, String)> = vec![];
    let s = html.as_bytes();
    let (mut i, mut count) = (0, 0);
    while let Some(at) = s[i..].iter().position(|b| *b == b'<') {
        i += at + 1;
        count += 1;
        if count > MOST_TAGS {
            break;
        }
        if html[i..].starts_with("!--") {
            i = html[i..].find("-->").map_or(s.len(), |e| i + e + 3);
            continue;
        }
        let end = s[i..].iter().position(|b| !b.is_ascii_alphanumeric()).map_or(s.len(), |e| i + e);
        let tag = html[i..end].to_ascii_lowercase();
        match tag.as_str() {
            "title" if title.is_none() => {
                let from = names(html, end).1.min(s.len());
                let to = html[from..].find("</").map_or(s.len(), |e| from + e);
                title = Some(html[from..to].chars().take(2000).collect());
                i = to;
            }
            // what's in there isn't a part of the page
            "script" | "style" | "svg" | "noscript" | "template" => {
                let from = names(html, end).1.min(s.len());
                let close = format!("</{tag}");
                i = s[from..].windows(close.len()).position(|w| w.eq_ignore_ascii_case(close.as_bytes())).map_or(s.len(), |e| from + e + 2);
            }
            "meta" | "link" => {
                let (all, to) = names(html, end);
                let get = |k: &str| all.iter().find(|a| a.0 == k).map(|a| a.1.as_str()).unwrap_or_default();
                if tag == "meta" {
                    let name = if get("property").is_empty() { get("name") } else { get("property") }.to_ascii_lowercase();
                    if !name.is_empty() && !get("content").is_empty() && metas.len() < 200 {
                        metas.push((name, get("content").to_string()));
                    }
                } else if !get("href").is_empty() && icons.len() < 50 {
                    let rel = get("rel").to_ascii_lowercase();
                    let side = get("sizes").split(['x', 'X']).next().and_then(|n| n.trim().parse::<u32>().ok()).unwrap_or(0).min(1024);
                    let worth = match () {
                        _ if rel.split_whitespace().any(|r| r == "apple-touch-icon") => Some(2000 + side),
                        // one that fits any size
                        _ if rel.split_whitespace().any(|r| r == "icon") => Some(if get("type") == "image/svg+xml" || get("href").ends_with(".svg") { 3000 } else { 100 + side }),
                        _ => None,
                    };
                    icons.extend(worth.map(|w| (w, get("href").to_string())));
                }
                i = to.min(s.len());
            }
            "body" => break,
            _ => i = end.max(i),
        }
    }
    let of = |l: &[&str]| l.iter().find_map(|k| metas.iter().find(|m| m.0 == *k).map(|m| m.1.clone()).filter(|v| !v.trim().is_empty()));
    icons.sort_by_key(|x| std::cmp::Reverse(x.0));
    // a mark is a better picture for a technology than one that's made for sharing
    let picture = icons.into_iter().map(|x| x.1).find_map(|p| joined(address, &plain(p.trim())));
    let picture = picture.or_else(|| of(&["og:image:secure_url", "og:image", "og:image:url", "twitter:image"]).and_then(|p| joined(address, &plain(p.trim()))));
    Said {
        title: tidy(&of(&["og:site_name"]).or_else(|| of(&["og:title", "twitter:title", "application-name"])).or(title).unwrap_or_default(), TITLE),
        description: tidy(&of(&["og:description", "description", "twitter:description"]).unwrap_or_default(), ABOUT),
        picture: picture.unwrap_or_default(),
    }
}

/// The scheme, the host with its port, and the rest of an address on the web.
fn parts(a: &str) -> Option<(&str, &str, &str)> {
    let (scheme, rest) = a.split_once("://").filter(|x| x.0.eq_ignore_ascii_case("https") || x.0.eq_ignore_ascii_case("http"))?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    (!host.is_empty() && !host.contains('@')).then_some((scheme, host, path))
}

/// The host of an address, as it's told to whoever is about to ask it.
pub fn host(a: &str) -> Option<String> {
    parts(a.trim()).map(|p| p.1.to_ascii_lowercase())
}

/// Where a link on a page leads. Nothing if that isn't on the web.
pub fn joined(base: &str, link: &str) -> Option<String> {
    let (scheme, host, path) = parts(base)?;
    let link = link.split('#').next().unwrap_or_default();
    if link.is_empty() || link.len() > 2000 || link.chars().any(|c| c.is_whitespace() || is_odd(c) || matches!(c, '<' | '>' | '"' | '\\')) {
        return None;
    }
    if parts(link).is_some() {
        return Some(link.into());
    }
    if let Some(r) = link.strip_prefix("//") {
        return Some(format!("{scheme}://{r}")).filter(|a| parts(a).is_some());
    }
    // such as `data:` or `javascript:`
    if link.find(':').is_some_and(|c| !link[..c].contains(['/', '?'])) {
        return None;
    }
    if link.starts_with('/') {
        return Some(format!("{scheme}://{host}{link}"));
    }
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let folder = path.rsplit_once('/').map_or("", |p| p.0);
    Some(format!("{scheme}://{host}{folder}/{link}"))
}

/// Whether two addresses are at the same host, or at what it's also called with `www.` before it. Such a step is taken without asking again.
pub fn is_same_place(a: &str, b: &str) -> bool {
    let plain = |a: &str| host(a).map(|h| h.strip_prefix("www.").map(String::from).unwrap_or(h));
    plain(a).is_some() && plain(a) == plain(b)
}

/// Signs that nobody sees, or that turn a text around.
pub fn is_odd(c: char) -> bool {
    c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}' | '\u{061c}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_says_what_it_is() {
        let html = r#"<!doctype html><html><head><!-- <title>No</title> --><meta charset=utf-8><script>var a = "<title>Not this</title>"</script>
            <title>
              Kafka &amp; friends &#8211; Home</title><META NAME='description' CONTENT="Streams &lt;b&gt;events&lt;/b&gt;  between&#x20;systems">
            <link rel="icon" href="/favicon.ico" sizes="32x32"><link rel="apple-touch-icon" sizes="180x180" href="img/touch.png"><meta property="og:image" content="https://cdn.example.com/a.png"></head>
            <body><meta name="description" content="Not this either"></body>"#;
        let s = read(html, "https://kafka.example.com/docs/index.html?x=1#y");
        assert_eq!(s, Said { title: "Kafka & friends – Home".into(), description: "Streams <b>events</b> between systems".into(), picture: "https://kafka.example.com/docs/img/touch.png".into() });
        assert_eq!(read("<meta property=og:site_name content=Kafka><meta property=og:image content=//cdn.example.com/x.png>", "http://a.example.com").picture, "http://cdn.example.com/x.png");
        assert_eq!(text_of(b"<title>Caf\xe9</title>", "text/html; charset=ISO-8859-1"), "<title>Café</title>");
        assert!(tidy(&"word ".repeat(300), ABOUT).chars().count() <= ABOUT);
    }

    #[test]
    fn links_only_lead_to_the_web() {
        let j = |l: &str| joined("https://a.example.com/b/c.html", l);
        assert_eq!(j("x.png").as_deref(), Some("https://a.example.com/b/x.png"));
        assert_eq!(j("/x.png?y=1").as_deref(), Some("https://a.example.com/x.png?y=1"));
        for no in ["data:image/png;base64,AAAA", "javascript:alert(1)", "file:///etc/passwd", "https://u:p@b.example.com/", "", "a b", "\\\\server\\x"] {
            assert_eq!(j(no), None, "{no}");
        }
        assert!(is_same_place("http://kafka.example.com/a", "https://www.kafka.example.com/") && !is_same_place("https://a.example.com", "https://b.example.com"));
    }

    #[test]
    fn anything_can_be_a_page() {
        let parts = ["<", ">", "</", "title", "<title", "<meta ", "name=", "content=", "\"", "'", "=", "&", "&#", ";", "&#xffffffff;", "é", "\u{202e}", "<!--", "-->", "<script", "/", " ", "<link rel=icon href=", "<svg"];
        let mut n: u64 = 9;
        for _ in 0..20_000 {
            let mut s = String::new();
            for _ in 0..14 {
                n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                s += parts[(n >> 33) as usize % parts.len()];
            }
            let x = read(&s, "https://a.example.com/");
            assert!(!x.title.chars().any(is_odd) && !x.description.chars().any(is_odd));
        }
        for s in ["<title>".repeat(100_000), "<script>".repeat(100_000), "<meta a=".repeat(100_000), format!("<title>{}", "x".repeat(900_000)), "&".repeat(900_000)] {
            read(&s, "https://a.example.com/");
        }
    }
}

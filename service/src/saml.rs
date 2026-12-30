//! SAML 2.0, as far as signing in needs it: what an identity provider says about itself, how it's asked who somebody is, and whether its answer
//! is one. Nothing here knows anybody, and nothing is kept. `docs/architecture/single-sign-on.md` says what's supported.
//!
//! An answer comes by way of the browser of whoever wants in, so all of it can be made up. Only the very text that was signed is looked at, and
//! not the document that it came in: whatever else somebody put around it isn't there.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use roxmltree::{Document, Node, ParsingOptions};
use samael_crypto::{Certificate, CryptoError, SignaturePolicy, verify_and_extract_signed};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;

const PROTOCOL: &str = "urn:oasis:names:tc:SAML:2.0:protocol";
const ASSERTION: &str = "urn:oasis:names:tc:SAML:2.0:assertion";
const METADATA: &str = "urn:oasis:names:tc:SAML:2.0:metadata";
const SIGNATURE: &str = "http://www.w3.org/2000/09/xmldsig#";
const REDIRECT: &str = "urn:oasis:names:tc:SAML:2.0:bindings:HTTP-Redirect";
const POST: &str = "urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST";
const SUCCESS: &str = "urn:oasis:names:tc:SAML:2.0:status:Success";
const BEARER: &str = "urn:oasis:names:tc:SAML:2.0:cm:bearer";
const MAIL_ID: &str = "urn:oasis:names:tc:SAML:1.1:nameid-format:emailAddress";
/// Clocks don't agree by more than this.
const APART: i64 = 3 * 60 * 1000;
/// Somebody can be in many groups, but not in that many.
pub const LONGEST: usize = 1 << 20;
/// How many certificates one provider can have, while one takes the place of another.
pub const CERTIFICATES: usize = 6;

/// An identity provider.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Provider {
    /// What it's called. It's an address by habit, but nothing has to be there.
    pub entity: String,
    /// Where browsers are sent to sign in.
    pub url: String,
    /// What its answers are signed with, in base64. Any of them will do.
    pub certificates: Vec<String>,
    /// Where all of the above can be read, if it's to be looked up now and then.
    pub metadata_url: Option<String>,
    /// What it calls the mail address, the name and the groups of somebody. Without it the usual names are tried.
    pub email: Option<String>,
    pub name: Option<String>,
    pub groups: Option<String>,
}

/// This server, as a provider knows it. It's another one for each organization, so what was said to one is worth nothing to another.
#[derive(Clone, Debug)]
pub struct Here {
    pub entity: String,
    /// Where answers go.
    pub answers: String,
}

impl Here {
    pub fn new(address: &str, organization: &str) -> Here {
        Here { entity: format!("{address}/saml/{organization}"), answers: format!("{address}/saml/{organization}/acs") }
    }

    /// What providers read to know this server.
    pub fn metadata(&self) -> String {
        let (entity, answers) = (escaped(&self.entity), escaped(&self.answers));
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<md:EntityDescriptor xmlns:md=\"{METADATA}\" entityID=\"{entity}\">\n  \
             <md:SPSSODescriptor AuthnRequestsSigned=\"false\" WantAssertionsSigned=\"true\" protocolSupportEnumeration=\"{PROTOCOL}\">\n    \
             <md:NameIDFormat>urn:oasis:names:tc:SAML:2.0:nameid-format:persistent</md:NameIDFormat>\n    <md:NameIDFormat>{MAIL_ID}</md:NameIDFormat>\n    \
             <md:AssertionConsumerService Binding=\"{POST}\" Location=\"{answers}\" index=\"0\" isDefault=\"true\"/>\n  </md:SPSSODescriptor>\n</md:EntityDescriptor>\n"
        )
    }
}

fn escaped(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

// ------------------------------------------------------------------- certificates

/// What people see of a certificate.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shown {
    /// Its SHA-256, by which it's told from others.
    pub print: String,
    pub begins: i64,
    /// It still counts after that, as many providers go on with it, and nobody would get in any more. But it's time for a new one.
    pub ends: i64,
}

fn certificate(s: &str) -> Result<Certificate, String> {
    let bare: String = s.lines().filter(|l| !l.contains("-----")).flat_map(str::chars).filter(|c| !c.is_whitespace()).collect();
    if bare.is_empty() || bare.len() > 32 << 10 {
        return Err("There's no certificate in this.".into());
    }
    let c = Certificate::from_base64(&bare).map_err(|_| "The certificate can't be read. It's a text that begins with -----BEGIN CERTIFICATE-----.")?;
    // it's looked at now whether it can be used, and not when somebody wants to sign in
    let key = c.public_key().map_err(|_| "The certificate has a key of a kind that can't be used. RSA with 2048 bits or more, and the curves P-256 to P-521 can.")?;
    if key.rsa_bits().is_some_and(|b| b < 2048) {
        return Err("The key of the certificate is too short. It needs 2048 bits at least.".into());
    }
    Ok(c)
}

/// A certificate as it's kept. Reads what's between `BEGIN` and `END`, or that alone.
pub fn tidy(s: &str) -> Result<String, String> {
    certificate(s).map(|c| c.to_base64())
}

pub fn shown(kept: &str) -> Option<Shown> {
    let c = certificate(kept).ok()?;
    let ms = |t: jiff::Timestamp| t.as_millisecond();
    Some(Shown { print: crate::hex(&c.fingerprint_sha256()), begins: ms(c.not_before()), ends: ms(c.not_after()) })
}

pub fn print(kept: &str) -> String {
    shown(kept).map(|s| s.print).unwrap_or_default()
}

// ----------------------------------------------------------------------- metadata

fn read(xml: &str) -> Result<Document<'_>, String> {
    if !is_modest(xml) {
        return Err("This XML is larger or more tangled than anything that's needed for signing in.".into());
    }
    // nothing in it is ever looked up elsewhere, nor made of other parts of it
    Document::parse_with_options(xml, ParsingOptions { allow_dtd: false, nodes_limit: 100_000, ..Default::default() }).map_err(|_| "This isn't XML that can be read.".into())
}

/// Whether an XML is of a kind that's no trouble to read. A small one can be made that takes gigabytes, as each element has all the namespaces of
/// those around it. This only counts, and goes through it once.
fn is_modest(xml: &str) -> bool {
    const TAGS: usize = 20_000;
    const DEEP: usize = 60;
    const ATTRIBUTES: usize = 100;
    const NAMESPACES: usize = 20;
    let b = xml.as_bytes();
    let (mut i, mut tags, mut deep) = (0, 0, 0usize);
    while let Some(at) = b[i..].iter().position(|c| *c == b'<') {
        i += at + 1;
        let (closes, says) = (b.get(i) == Some(&b'/'), matches!(b.get(i), Some(b'!' | b'?')));
        let (mut quote, mut attributes, mut namespaces) = (0u8, 0, 0);
        let begun = i;
        while i < b.len() {
            match b[i] {
                q if quote != 0 => if q == quote { quote = 0 },
                b'>' => break,
                // what's in a comment has no quotes that matter
                q @ (b'"' | b'\'') if !says => quote = q,
                b'=' => {
                    attributes += 1;
                    let name = b[begun..i].rsplit(|c| c.is_ascii_whitespace()).find(|w| !w.is_empty()).unwrap_or_default();
                    namespaces += usize::from(name.starts_with(b"xmlns"));
                }
                _ => {}
            }
            i += 1;
            if attributes > ATTRIBUTES && !says || namespaces > NAMESPACES {
                return false;
            }
        }
        if says {
            continue;
        }
        tags += 1;
        if closes {
            deep = deep.saturating_sub(1);
        } else if i > begun && b.get(i - 1) != Some(&b'/') {
            deep += 1;
        }
        if tags > TAGS || deep > DEEP {
            return false;
        }
    }
    true
}

fn is(n: &Node, ns: &str, name: &str) -> bool {
    n.is_element() && n.tag_name().namespace() == Some(ns) && n.tag_name().name() == name
}

/// All children of a kind.
fn within<'a, 'i>(n: Node<'a, 'i>, ns: &'static str, name: &'static str) -> impl Iterator<Item = Node<'a, 'i>> + use<'a, 'i> {
    n.children().filter(move |c| is(c, ns, name))
}

/// All that's written in an element, also if there's a comment in the middle of it.
fn text(n: Node) -> String {
    n.children().filter(Node::is_text).filter_map(|t| t.text()).collect::<String>().trim().into()
}

/// An address that browsers are sent to.
pub fn web(url: &str) -> Result<String, String> {
    let bad = || format!("“{}” isn't an address that a browser can be sent to. It has to begin with https://.", url.chars().take(200).collect::<String>());
    let u = url::Url::parse(url.trim()).map_err(|_| bad())?;
    let here = matches!(u.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    if u.as_str().len() > 2000 || u.scheme() != "https" && !(here && u.scheme() == "http") || !u.username().is_empty() || u.password().is_some() || u.fragment().is_some() {
        return Err(bad());
    }
    Ok(u.into())
}

/// Reads what a provider says about itself.
pub fn metadata(xml: &str) -> Result<Provider, String> {
    let d = read(xml.trim_start_matches('\u{feff}').trim())?;
    let all: Vec<Node> = d.descendants().filter(|n| is(n, METADATA, "EntityDescriptor") && within(*n, METADATA, "IDPSSODescriptor").next().is_some()).collect();
    let [e] = all[..] else {
        return Err(if all.is_empty() { "This isn't the metadata of an identity provider." } else { "There's more than one identity provider in this. Take the metadata of only one." }.into());
    };
    let entity = e.attribute("entityID").unwrap_or_default().trim().to_string();
    let role = within(e, METADATA, "IDPSSODescriptor").next().expect("it was looked for");
    let url = within(role, METADATA, "SingleSignOnService").find(|s| s.attribute("Binding") == Some(REDIRECT)).and_then(|s| s.attribute("Location"));
    let url = url.ok_or("The provider doesn't say where to sign in with HTTP-Redirect, which is needed.")?;
    let mut certificates: Vec<String> = vec![];
    for k in within(role, METADATA, "KeyDescriptor").filter(|k| k.attribute("use").is_none_or(|u| u == "signing")) {
        for c in k.descendants().filter(|n| is(n, SIGNATURE, "X509Certificate")) {
            let c = tidy(&text(c))?;
            if !certificates.contains(&c) {
                certificates.push(c);
            }
        }
    }
    checked(Provider { entity, url: url.into(), certificates, ..Default::default() })
}

/// Whether something can be a provider at all.
pub fn checked(mut p: Provider) -> Result<Provider, String> {
    p.entity = p.entity.trim().into();
    if p.entity.is_empty() || p.entity.len() > 1024 {
        return Err("What the provider calls itself is missing. It's the entity ID, or the issuer.".into());
    }
    p.url = web(&p.url)?;
    p.certificates = p.certificates.iter().map(|c| tidy(c)).collect::<Result<_, _>>()?;
    p.certificates.dedup();
    if p.certificates.is_empty() {
        return Err("There's no certificate, so nobody could tell whether an answer is from this provider.".into());
    }
    if p.certificates.len() > CERTIFICATES {
        return Err(format!("There can be {CERTIFICATES} certificates at most."));
    }
    for n in [&mut p.email, &mut p.name, &mut p.groups] {
        *n = n.take().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        if n.as_ref().is_some_and(|s| s.len() > 500) {
            return Err("The name of an attribute is too long.".into());
        }
    }
    Ok(p)
}

// ------------------------------------------------------------------------- asking

/// The address that asks a provider who somebody is. `id` comes back in the answer, and so does `relay`, next to it.
pub fn ask(here: &Here, p: &Provider, id: &str, relay: &str, now: i64, anew: bool) -> Result<String, String> {
    let time = chrono::DateTime::from_timestamp_millis(now).unwrap_or_default().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let anew = if anew { " ForceAuthn=\"true\"" } else { "" };
    let xml = format!(
        "<samlp:AuthnRequest xmlns:samlp=\"{PROTOCOL}\" xmlns:saml=\"{ASSERTION}\" ID=\"{id}\" Version=\"2.0\" IssueInstant=\"{time}\" Destination=\"{}\"{anew} \
         AssertionConsumerServiceURL=\"{}\" ProtocolBinding=\"{POST}\"><saml:Issuer>{}</saml:Issuer><samlp:NameIDPolicy AllowCreate=\"true\"/></samlp:AuthnRequest>",
        escaped(&p.url), escaped(&here.answers), escaped(&here.entity)
    );
    let mut z = flate2::write::DeflateEncoder::new(vec![], flate2::Compression::default());
    let packed = z.write_all(xml.as_bytes()).and_then(|()| z.finish()).map_err(|e| e.to_string())?;
    let mut u = url::Url::parse(&p.url).map_err(|e| e.to_string())?;
    u.query_pairs_mut().append_pair("SAMLRequest", &STANDARD.encode(packed)).append_pair("RelayState", relay);
    Ok(u.into())
}

// ------------------------------------------------------------------------ answers

/// Who somebody is, as their provider says.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Said {
    /// What the provider calls them. It stays the same, whatever their address is.
    pub subject: String,
    pub email: String,
    pub name: Option<String>,
    pub groups: Vec<String>,
    /// Until when the provider wants them to be signed in.
    pub ends: Option<i64>,
    /// The print of the certificate that it was signed with.
    pub certificate: String,
    /// What else there is about them, by name, to find out what's what.
    pub attributes: BTreeMap<String, Vec<String>>,
}

/// What comes back by the browser, as text.
pub fn unpacked(form: &str) -> Result<String, String> {
    if form.len() > LONGEST * 4 / 3 + 4 {
        return Err("The answer of the identity provider is too long.".into());
    }
    let bare: String = form.chars().filter(|c| !c.is_whitespace()).collect();
    STANDARD.decode(bare).ok().and_then(|b| String::from_utf8(b).ok()).ok_or_else(|| "The answer of the identity provider can't be read.".into())
}

/// What an answer says it's an answer to. Whoever made it up can say anything, so this only tells what to say if it's of no use.
/// It isn't read for that, as this is asked before it's known that anybody wanted an answer.
pub fn answers_something(xml: &str) -> bool {
    let first = xml.match_indices('<').map(|(i, _)| &xml[i + 1..]).find(|r| !r.starts_with(['?', '!'])).unwrap_or_default();
    first[..first.find('>').unwrap_or(first.len())].contains("InResponseTo")
}

/// How what's told begins if a provider says no. What comes after it isn't signed, so it's of no use to anybody but whoever was refused.
pub const REFUSED: &str = "The identity provider didn't sign you in: ";

fn when(s: Option<&str>) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s?.trim()).ok().map(|t| t.timestamp_millis())
}

/// What providers usually call things.
const EMAILS: [&str; 7] = [
    "email", "mail", "emailaddress", "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/emailaddress", "urn:oid:0.9.2342.19200300.100.1.3", "urn:oid:1.2.840.113549.1.9.1", "user.email",
];
const NAMES: [&str; 6] = [
    "displayname", "http://schemas.microsoft.com/identity/claims/displayname", "urn:oid:2.16.840.1.113730.3.1.241", "name", "cn", "urn:oid:2.5.4.3",
];
const FIRST: [&str; 5] = ["firstname", "givenname", "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/givenname", "urn:oid:2.5.4.42", "user.firstname"];
const LAST: [&str; 6] = ["lastname", "surname", "sn", "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/surname", "urn:oid:2.5.4.4", "user.lastname"];
const GROUPS: [&str; 5] = [
    "groups", "group", "http://schemas.microsoft.com/ws/2008/06/identity/claims/groups", "http://schemas.microsoft.com/ws/2008/06/identity/claims/role", "role",
];

/// Reads an answer to the request `asked`. What's wrong with it is told in a way that helps an admin, and gives nothing away.
pub fn answer(xml: &str, here: &Here, p: &Provider, asked: &str, now: i64) -> Result<Said, String> {
    let d = read(xml)?;
    let r = d.root_element();
    if !is(&r, PROTOCOL, "Response") {
        return Err("This isn't an answer of an identity provider.".into());
    }
    // a refusal often isn't signed. It lets nobody in, so it can be believed
    if let Some(why) = refused(r) {
        return Err(format!("{REFUSED}{why}"));
    }
    let certificates: Vec<Certificate> = p.certificates.iter().map(|c| certificate(c)).collect::<Result<_, _>>()?;
    let policy = SignaturePolicy::default().with_max_xml_bytes(LONGEST).with_max_signatures(2);
    let signed = verify_and_extract_signed(xml, &certificates, &policy).map_err(|e| unsigned(&e))?;
    if signed.has_encrypted_assertion() {
        return Err("The provider encrypts what it says, which can't be read here. Turn that off: it's sent with https anyway, and it's signed.".into());
    }
    let print = p.certificates.get(signed.matched_cert_index()).map(|c| self::print(c)).unwrap_or_default();

    // from here on nothing else is looked at than what was signed
    let d = read(signed.xml())?;
    let root = d.root_element();
    let a = if is(&root, PROTOCOL, "Response") {
        if refused(root).is_some() || root.attribute("InResponseTo").is_some_and(|i| i != asked) || root.attribute("Destination").is_some_and(|d| d != here.answers) {
            return Err("The answer isn't meant for this.".into());
        }
        if within(root, ASSERTION, "Issuer").next().is_some_and(|i| text(i) != p.entity) {
            return Err(other_issuer(&within(root, ASSERTION, "Issuer").next().map(text).unwrap_or_default()));
        }
        let mut all = within(root, ASSERTION, "Assertion");
        match (all.next(), all.next()) {
            (Some(a), None) => a,
            _ => return Err("The provider has to say exactly one thing about who somebody is.".into()),
        }
    } else if is(&root, ASSERTION, "Assertion") {
        root
    } else {
        return Err("What's signed isn't about who somebody is.".into());
    };
    if a.attribute("Version") != Some("2.0") {
        return Err("The provider doesn't speak SAML 2.0.".into());
    }
    let issuer = within(a, ASSERTION, "Issuer").next().map(text).unwrap_or_default();
    if issuer != p.entity {
        return Err(other_issuer(&issuer));
    }
    conditions(a, here, now)?;
    let subject = within(a, ASSERTION, "Subject").next().ok_or("The provider doesn't say who it's about.")?;
    let id = within(subject, ASSERTION, "NameID").next().ok_or("The provider doesn't say who it's about. There's no NameID, or it's encrypted.")?;
    if !within(subject, ASSERTION, "SubjectConfirmation").any(|c| confirms(c, here, asked, now)) {
        return Err("The answer isn't meant for this server, isn't an answer to this request, or came too late. Look whether the address for answers (ACS URL) at the provider is the one that's shown here, and whether the clocks are right.".into());
    }
    let format = id.attribute("Format").unwrap_or_default();
    if format.ends_with(":transient") {
        return Err("The provider gives people another name each time (a transient NameID), so nobody could be known again. Have it send one that stays.".into());
    }
    let subject = text(id);
    if subject.is_empty() || subject.len() > 500 {
        return Err("The provider doesn't say who it's about.".into());
    }
    let statement = within(a, ASSERTION, "AuthnStatement").next().ok_or("The provider doesn't say that somebody signed in.")?;
    let ends = statement.attribute("SessionNotOnOrAfter").map(|e| when(Some(e)).ok_or("The provider gives a time that can't be read.")).transpose()?;
    if ends.is_some_and(|e| e <= now - APART) {
        return Err("The session at the provider is over already.".into());
    }

    let mut attributes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for x in within(a, ASSERTION, "AttributeStatement").flat_map(|s| within(s, ASSERTION, "Attribute")).take(500) {
        let Some(name) = x.attribute("Name") else { continue };
        let values = within(x, ASSERTION, "AttributeValue").map(text).filter(|v| !v.is_empty());
        attributes.entry(name.into()).or_default().extend(values);
    }
    let find = |own: &Option<String>, usual: &[&str]| -> Vec<String> {
        match own {
            Some(n) => attributes.get(n).cloned().unwrap_or_default(),
            None => usual.iter().find_map(|u| attributes.iter().find(|(k, v)| k.eq_ignore_ascii_case(u) && !v.is_empty())).map(|x| x.1.clone()).unwrap_or_default(),
        }
    };
    let one = |l: Vec<String>| l.into_iter().next();
    let is_address = p.email.is_none() && (format == MAIL_ID || !format.ends_with(":persistent") && subject.contains('@'));
    let of_id = is_address.then(|| subject.clone());
    let email = one(find(&p.email, &EMAILS)).or(of_id).map(|e| e.trim().to_lowercase()).unwrap_or_default();
    let is_mail = email.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.contains('@')) && email.len() <= 254 && !email.chars().any(|c| c.is_whitespace() || c.is_control());
    if !is_mail {
        return Err(match &p.email {
            Some(n) => format!("There's no mail address in the attribute {n}."),
            None => "The provider doesn't tell the mail address. Have it send one, as an attribute that's called email.".into(),
        });
    }
    let name = one(find(&p.name, &NAMES)).or_else(|| {
        let l: Vec<String> = [one(find(&None, &FIRST)), one(find(&None, &LAST))].into_iter().flatten().collect();
        (!l.is_empty()).then(|| l.join(" "))
    });
    Ok(Said { subject, email, name, groups: find(&p.groups, &GROUPS), ends, certificate: print, attributes })
}

fn other_issuer(i: &str) -> String {
    format!("The answer is from “{}”, and not from the provider that's set here.", i.chars().take(200).collect::<String>())
}

/// Why a provider says no, in its own words.
fn refused(r: Node) -> Option<String> {
    let s = within(r, PROTOCOL, "Status").next()?;
    let code = within(s, PROTOCOL, "StatusCode").next()?;
    if code.attribute("Value") == Some(SUCCESS) {
        return None;
    }
    let last = |v: &str| v.rsplit(':').next().unwrap_or_default().to_string();
    let codes = std::iter::once(code).chain(within(code, PROTOCOL, "StatusCode")).filter_map(|c| c.attribute("Value").map(last)).collect::<Vec<_>>().join(", ");
    let message = within(s, PROTOCOL, "StatusMessage").next().map(text).filter(|m| !m.is_empty()).map(|m| format!(" ({m})")).unwrap_or_default();
    Some(format!("{codes}{message}").chars().filter(|c| !c.is_control()).take(300).collect())
}

fn unsigned(e: &CryptoError) -> String {
    match e {
        CryptoError::MissingSignature => "The answer isn't signed. Have the provider sign the response or the assertion.".into(),
        CryptoError::SignatureAlgorithmNotAllowed { .. } | CryptoError::DigestAlgorithmNotAllowed { .. } => "The answer is signed in a way that isn't safe any more. Have the provider use SHA-256.".into(),
        CryptoError::InputTooLarge { .. } => "The answer of the identity provider is too long.".into(),
        _ => "The signature isn't by the provider that's set here. Maybe it has a new certificate, which has to be added.".into(),
    }
}

/// Whether it still counts, and here.
fn conditions(a: Node, here: &Here, now: i64) -> Result<(), String> {
    let mut all = within(a, ASSERTION, "Conditions");
    let (Some(c), None) = (all.next(), all.next()) else { return Err("The provider doesn't say for whom its answer is.".into()) };
    let time = |k: &str| c.attribute(k).map(|t| when(Some(t)).ok_or("The provider gives a time that can't be read.")).transpose();
    if time("NotBefore")?.is_some_and(|t| t > now + APART) || time("NotOnOrAfter")?.is_some_and(|t| t <= now - APART) {
        return Err("The answer doesn't count at this time. Look whether the clocks of this server and of the provider are right.".into());
    }
    let mut meant = false;
    for x in c.children().filter(Node::is_element) {
        if is(&x, ASSERTION, "AudienceRestriction") {
            if !within(x, ASSERTION, "Audience").any(|u| text(u) == here.entity) {
                return Err("The answer is for somebody else. Look whether the entity ID (audience) at the provider is the one that's shown here.".into());
            }
            meant = true;
        } else if !is(&x, ASSERTION, "OneTimeUse") && !is(&x, ASSERTION, "ProxyRestriction") {
            // what isn't understood could mean that it doesn't count
            return Err("The provider sets a condition that isn't known here.".into());
        }
    }
    if meant { Ok(()) } else { Err("The provider doesn't say for whom its answer is. Set the entity ID (audience) there.".into()) }
}

/// Whether whoever brings it may use it: it's an answer to this request, sent to this address, just now.
fn confirms(c: Node, here: &Here, asked: &str, now: i64) -> bool {
    let Some(d) = within(c, ASSERTION, "SubjectConfirmationData").next().filter(|_| c.attribute("Method") == Some(BEARER)) else { return false };
    d.attribute("Recipient") == Some(&here.answers)
        && d.attribute("InResponseTo") == Some(asked)
        && when(d.attribute("NotOnOrAfter")).is_some_and(|t| t > now - APART)
        && d.attribute("NotBefore").is_none_or(|t| when(Some(t)).is_some_and(|t| t <= now + APART))
}

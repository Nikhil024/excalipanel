//! An identity provider that speaks SAML and says whatever a test wants. What it says is signed by another implementation than the one that the
//! server checks it with.

use super::*;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use samael_crypto::{Certificate, CertificateParams, KeySpec, PrivateKey};
use std::io::Read;

pub const PROTOCOL: &str = "urn:oasis:names:tc:SAML:2.0:protocol";
pub const ASSERTION: &str = "urn:oasis:names:tc:SAML:2.0:assertion";
pub const RSA_SHA256: &str = "http://www.w3.org/2001/04/xmldsig-more#rsa-sha256";
pub const SHA256: &str = "http://www.w3.org/2001/04/xmlenc#sha256";

/// What a provider signs with.
#[derive(Clone)]
pub struct Pair {
    pub key: String,
    pub certificate: String,
}

impl Pair {
    pub fn new(days: u32) -> Pair {
        Pair::of(KeySpec::Rsa2048, days)
    }
    pub fn of(kind: KeySpec, days: u32) -> Pair {
        let key = PrivateKey::generate(kind).unwrap();
        let now = jiff::Timestamp::from_millisecond(START).unwrap();
        let certificate = Certificate::self_signed_at(&key, &CertificateParams::new("A provider", days), now).unwrap();
        Pair { key: key.to_pkcs8_pem().unwrap().as_str().to_string(), certificate: certificate.to_pem().unwrap() }
    }
}

/// What was asked, and where the browser is on the way.
#[derive(Clone, Debug)]
pub struct Asked {
    pub id: String,
    pub relay: String,
    pub xml: String,
    pub cookie: String,
}

/// What's said. Tests change some of it.
#[derive(Clone)]
pub struct Says {
    pub issuer: String,
    pub audience: String,
    pub recipient: String,
    pub destination: Option<String>,
    pub to: Option<String>,
    pub subject: String,
    pub format: &'static str,
    pub attributes: Vec<(String, Vec<String>)>,
    /// In milliseconds from now.
    pub from: i64,
    pub until: i64,
    pub session: Option<i64>,
    pub signs: Signs,
    pub method: &'static str,
    pub digest: &'static str,
    pub pair: Pair,
    /// Put into the assertion before it's signed.
    pub more: String,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Signs {
    Assertion,
    Response,
    Both,
    Nothing,
}

#[derive(Clone)]
pub struct SamlIdp {
    pub entity: String,
    pub url: String,
    pub pair: Pair,
}

fn time(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).unwrap().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

fn signature(id: &str, method: &str, digest: &str) -> String {
    format!(
        "<ds:Signature xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><ds:SignedInfo><ds:CanonicalizationMethod Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/><ds:SignatureMethod Algorithm=\"{method}\"/>\
         <ds:Reference URI=\"#{id}\"><ds:Transforms><ds:Transform Algorithm=\"http://www.w3.org/2000/09/xmldsig#enveloped-signature\"/><ds:Transform Algorithm=\"http://www.w3.org/2001/10/xml-exc-c14n#\"/></ds:Transforms>\
         <ds:DigestMethod Algorithm=\"{digest}\"/><ds:DigestValue/></ds:Reference></ds:SignedInfo><ds:SignatureValue/></ds:Signature>"
    )
}

/// Fills in the first signature that's empty.
pub fn sign(xml: &str, p: &Pair) -> String {
    let mut keys = bergshamra_keys::KeysManager::new();
    keys.add_key(bergshamra_keys::loader::load_pem_auto(p.key.as_bytes(), None).unwrap());
    bergshamra_dsig::sign::sign(&bergshamra_dsig::DsigContext::new(keys), xml).unwrap()
}

impl SamlIdp {
    pub fn new(name: &str) -> SamlIdp {
        SamlIdp { entity: format!("https://{name}.example/idp"), url: format!("https://{name}.example/sso?tenant=1"), pair: Pair::new(400) }
    }

    pub fn metadata(&self) -> String {
        let bare: String = self.pair.certificate.lines().filter(|l| !l.contains("---")).collect();
        format!(
            "<?xml version=\"1.0\"?><md:EntityDescriptor xmlns:md=\"urn:oasis:names:tc:SAML:2.0:metadata\" entityID=\"{}\"><md:IDPSSODescriptor protocolSupportEnumeration=\"{PROTOCOL}\">\
             <md:KeyDescriptor use=\"signing\"><ds:KeyInfo xmlns:ds=\"http://www.w3.org/2000/09/xmldsig#\"><ds:X509Data><ds:X509Certificate>{bare}</ds:X509Certificate></ds:X509Data></ds:KeyInfo></md:KeyDescriptor>\
             <md:SingleSignOnService Binding=\"urn:oasis:names:tc:SAML:2.0:bindings:HTTP-POST\" Location=\"https://wrong.example/\"/>\
             <md:SingleSignOnService Binding=\"urn:oasis:names:tc:SAML:2.0:bindings:HTTP-Redirect\" Location=\"{}\"/></md:IDPSSODescriptor></md:EntityDescriptor>",
            self.entity, self.url
        )
    }

    pub fn says(&self, s: &Server, organization: &str, email: &str, name: &str) -> Says {
        let here = format!("{}/saml/{organization}", s.address);
        Says {
            issuer: self.entity.clone(), audience: here.clone(), recipient: format!("{here}/acs"), destination: Some(format!("{here}/acs")), to: None, subject: format!("id-of-{email}"), format: "urn:oasis:names:tc:SAML:2.0:nameid-format:persistent",
            attributes: vec![("email".into(), vec![email.into()]), ("displayName".into(), vec![name.into()])], from: -1000, until: 5 * 60_000, session: None, signs: Signs::Assertion, method: RSA_SHA256, digest: SHA256, pair: self.pair.clone(), more: String::new(),
        }
    }
}

impl Says {
    pub fn with(mut self, name: &str, values: &[&str]) -> Says {
        self.attributes.retain(|a| a.0 != name);
        self.attributes.push((name.into(), values.iter().map(|v| v.to_string()).collect()));
        self
    }

    pub fn assertion(&self, asked: &str, now: i64) -> String {
        let at: String = self.attributes.iter().map(|(n, v)| format!("<saml:Attribute Name=\"{n}\">{}</saml:Attribute>", v.iter().map(|v| format!("<saml:AttributeValue>{v}</saml:AttributeValue>")).collect::<String>())).collect();
        let id = format!("_a{}", new_id().replace('-', ""));
        let signs = matches!(self.signs, Signs::Assertion | Signs::Both);
        let (from, until) = (time(now + self.from), time(now + self.until));
        let session = self.session.map(|t| format!(" SessionNotOnOrAfter=\"{}\"", time(now + t))).unwrap_or_default();
        let to = self.to.clone().unwrap_or(asked.into());
        let xml = format!(
            "<saml:Assertion xmlns:saml=\"{ASSERTION}\" ID=\"{id}\" Version=\"2.0\" IssueInstant=\"{from}\"><saml:Issuer>{}</saml:Issuer>{}<saml:Subject><saml:NameID Format=\"{}\">{}</saml:NameID>\
             <saml:SubjectConfirmation Method=\"urn:oasis:names:tc:SAML:2.0:cm:bearer\"><saml:SubjectConfirmationData InResponseTo=\"{to}\" Recipient=\"{}\" NotOnOrAfter=\"{until}\"/></saml:SubjectConfirmation></saml:Subject>\
             <saml:Conditions NotBefore=\"{from}\" NotOnOrAfter=\"{until}\"><saml:AudienceRestriction><saml:Audience>{}</saml:Audience></saml:AudienceRestriction>{}</saml:Conditions>\
             <saml:AuthnStatement AuthnInstant=\"{from}\"{session}><saml:AuthnContext><saml:AuthnContextClassRef>urn:oasis:names:tc:SAML:2.0:ac:classes:Password</saml:AuthnContextClassRef></saml:AuthnContext></saml:AuthnStatement>\
             <saml:AttributeStatement>{at}</saml:AttributeStatement></saml:Assertion>",
            self.issuer, if signs { signature(&id, self.method, self.digest) } else { String::new() }, self.format, self.subject, self.recipient, self.audience, self.more
        );
        if signs { sign(&xml, &self.pair) } else { xml }
    }

    /// What's around assertions.
    pub fn around(&self, inside: &str, asked: &str, now: i64) -> String {
        let id = format!("_r{}", new_id().replace('-', ""));
        let signs = matches!(self.signs, Signs::Response | Signs::Both);
        let destination = self.destination.as_ref().map(|d| format!(" Destination=\"{d}\"")).unwrap_or_default();
        let to = self.to.clone().unwrap_or(asked.into());
        let to = if to.is_empty() { String::new() } else { format!(" InResponseTo=\"{to}\"") };
        let xml = format!(
            "<samlp:Response xmlns:samlp=\"{PROTOCOL}\" ID=\"{id}\" Version=\"2.0\" IssueInstant=\"{}\"{destination}{to}><saml:Issuer xmlns:saml=\"{ASSERTION}\">{}</saml:Issuer>{}\
             <samlp:Status><samlp:StatusCode Value=\"urn:oasis:names:tc:SAML:2.0:status:Success\"/></samlp:Status>{inside}</samlp:Response>",
            time(now), self.issuer, if signs { signature(&id, self.method, self.digest) } else { String::new() }
        );
        if signs { sign(&xml, &self.pair) } else { xml }
    }

    pub fn answer(&self, asked: &str, now: i64) -> String {
        self.around(&self.assertion(asked, now), asked, now)
    }
}

/// Finds a part of an address or of what's sent in one.
pub fn part(url: &str, name: &str) -> Option<String> {
    let q = url.split_once('?')?.1;
    serde_urlencoded::from_str::<Vec<(String, String)>>(q).ok()?.into_iter().find(|x| x.0 == name).map(|x| x.1)
}

fn cookies_of(a: &Answer) -> Vec<(String, String)> {
    let own = a.headers.iter().filter(|h| h.0 == "set-cookie").filter_map(|h| h.1.split(';').next()?.split_once('='));
    own.map(|(k, v)| (k.into(), v.into())).collect()
}

impl Server {
    /// Goes to where signing in begins, and gives what the provider is asked.
    pub fn set_out(&self, path: &str, cookie: &str) -> Result<Asked, Answer> {
        let a = http("GET", &format!("{}{path}", self.address), &[("cookie", cookie)], None);
        let Some(to) = a.header("location").filter(|l| l.contains("SAMLRequest=")).map(String::from) else { return Err(a) };
        let mut xml = String::new();
        flate2::read::DeflateDecoder::new(&STANDARD.decode(part(&to, "SAMLRequest").unwrap()).unwrap()[..]).read_to_string(&mut xml).unwrap();
        let id = xml.split(" ID=\"").nth(1).unwrap().split('"').next().unwrap().to_string();
        let cookie = std::iter::once(cookie.to_string()).filter(|c| !c.is_empty()).chain(cookies_of(&a).into_iter().map(|(k, v)| format!("{k}={v}"))).collect::<Vec<_>>().join("; ");
        Ok(Asked { id, relay: part(&to, "RelayState").unwrap(), xml, cookie })
    }

    /// The browser brings an answer, and goes on to where it's sent.
    pub fn bring(&self, organization: &str, xml: &str, a: &Asked) -> (Answer, Vec<(String, String)>) {
        let form = serde_urlencoded::to_string([("SAMLResponse", STANDARD.encode(xml)), ("RelayState", a.relay.clone())]).unwrap();
        // browsers don't send cookies along with a form of another page
        let at = http("POST", &format!("{}/saml/{organization}/acs", self.address), &[("accept", "text/html")], Some(("application/x-www-form-urlencoded", form.as_bytes())));
        let Some(to) = at.header("location").map(String::from) else { return (at, vec![]) };
        let b = http("GET", &format!("{}{to}", self.address), &[("cookie", &a.cookie), ("accept", "text/html")], None);
        let c = cookies_of(&b);
        (b, c)
    }

    /// Signs somebody in by single sign-on, with a new browser.
    pub fn by_sso(&self, organization: &str, says: &Says) -> Result<User, Answer> {
        let a = self.set_out(&format!("/sign-in/saml/{organization}"), "").unwrap();
        let (b, cookies) = self.bring(organization, &says.answer(&a.id, self.s.now()), &a);
        match cookies.into_iter().find(|c| c.0 == "excalipanel-session") {
            Some((_, token)) => {
                let u = User { id: String::new(), token, address: self.address.clone() };
                Ok(User { id: u.get("/me").ok()["user"].as_str().unwrap().into(), ..u })
            }
            None => Err(b),
        }
    }

    /// Makes the session of somebody be good for an organization that needs its single sign-on.
    pub fn prove(&self, organization: &str, u: &User, says: &Says) -> (Answer, Vec<(String, String)>) {
        let a = self.set_out(&format!("/sign-in/saml/{organization}?next=/o/{organization}"), &format!("excalipanel-session={}", u.token)).unwrap();
        self.bring(organization, &says.answer(&a.id, self.s.now()), &a)
    }

    /// Has an organization use a provider: it's prepared, tried by `admin`, and used.
    pub fn use_sso(&self, organization: &str, admin: &User, idp: &SamlIdp, says: &Says) {
        let at = format!("/organizations/{organization}/sso");
        admin.send("PUT", &format!("{at}/next"), Some(json!({ "metadata": idp.metadata() }))).ok();
        let a = self.set_out(&format!("/sign-in/saml/{organization}?try=1"), &format!("excalipanel-session={}", admin.token)).unwrap();
        let (b, _) = self.bring(organization, &says.answer(&a.id, self.s.now()), &a);
        assert_eq!(b.header("location"), Some(format!("/o/{organization}/sign-in").as_str()), "{}", b.text);
        let v = admin.get(&at).ok();
        assert_eq!(v["tried"]["problem"], Value::Null);
        admin.send("POST", &format!("{at}/use"), Some(json!({}))).ok();
    }
}

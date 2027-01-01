//! An organization with people in all roles, a mailbox, and a DNS that says whatever a test wants.

use super::*;
use excalipanel_service::joining::Dns;
use excalipanel_service::mail::{Mail, Mailbox};

/// What domains say of themselves. Nothing if it isn't reached.
#[derive(Debug, Default)]
pub struct Names {
    pub all: Mutex<Option<HashMap<String, Vec<String>>>>,
}

impl Dns for Names {
    fn txt(&self, name: &str) -> Result<Vec<String>, String> {
        self.all.lock().unwrap().as_ref().map(|a| a.get(name).cloned().unwrap_or_default()).ok_or("nobody answers".into())
    }
}

/// Ann runs Acme, with a landscape. Ben edits, Cleo looks. Dan runs Other, and Eve is nowhere.
pub struct Company {
    pub s: Server,
    pub o: Id,
    pub l: Id,
    pub other: Id,
    pub ann: User,
    pub ben: User,
    pub cleo: User,
    pub dan: User,
    pub eve: User,
    pub post: Arc<Mailbox>,
    pub dns: Arc<Names>,
}

pub fn company(name: &str) -> Company {
    company_with(name, |_| {})
}

pub fn company_with(name: &str, change: impl FnOnce(&mut Config)) -> Company {
    let (post, dns) = (Arc::new(Mailbox::default()), Arc::new(Names { all: Mutex::new(Some(HashMap::new())) }));
    let (p, d) = (post.clone(), dns.clone());
    let s = Server::with(folder(name), |c| {
        c.mail = Some(p);
        c.dns = d;
        c.operators = vec!["olga@example.com".into()];
        change(c);
    });
    let [ann, ben, cleo, dan, eve] = ["Ann", "Ben", "Cleo", "Dan", "Eve"].map(|n| s.user(n));
    let o = ann.organization("Acme");
    let other = dan.organization("Other");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");
    Company { s, o, l, other, ann, ben, cleo, dan, eve, post, dns }
}

impl Company {
    /// An address below the organization.
    pub fn at(&self, path: &str) -> String {
        format!("/organizations/{}{path}", self.o)
    }

    /// Somebody whose address is another one than that of their name.
    pub fn user_at(&self, name: &str, email: &str) -> User {
        let id = self.s.s.known_user("test", &format!("sub-{email}"), email, Some(name)).unwrap();
        let token = self.s.s.add_session(&id, "Tests").unwrap();
        User { id, token, address: self.s.address.clone() }
    }

    /// Sends what's waiting, and gives what arrived.
    pub fn mail(&self) -> Vec<Mail> {
        self.s.s.send_mail().unwrap();
        self.post.take()
    }

    pub fn invite(&self, by: &User, v: Value) -> Answer {
        by.send("POST", &self.at("/invitations"), Some(v))
    }

    /// What's asked for by somebody of each kind: an admin, an editor, a viewer, and an admin of another organization.
    pub fn each(&self, method: &str, path: &str, body: Option<Value>) -> [u16; 4] {
        [&self.ann, &self.ben, &self.cleo, &self.dan].map(|u| u.send(method, path, body.clone()).status)
    }
}

/// The part of the address in a mail that only its receiver knows.
pub fn token_in(text: &str) -> String {
    text.split("/invitations/").nth(1).expect("there's an address in it").split_whitespace().next().unwrap().to_string()
}

impl Company {
    /// Has a domain be the organization's.
    pub fn own_domain(&self, domain: &str) -> String {
        let d = self.ann.send("POST", &self.at("/domains"), Some(json!({ "domain": domain }))).ok();
        self.dns.all.lock().unwrap().as_mut().unwrap().insert(d["record"].as_str().unwrap().into(), vec![d["value"].as_str().unwrap().into()]);
        let id = d["id"].as_str().unwrap().to_string();
        assert!(self.ann.send("POST", &self.at(&format!("/domains/{id}/check")), Some(json!({}))).ok()["proven"].is_i64());
        id
    }

    /// Acme with single sign-on, that Ann tried.
    pub fn with_sso(&self) -> super::saml::SamlIdp {
        self.own_domain("example.com");
        let idp = super::saml::SamlIdp::new("acme");
        self.s.use_sso(&self.o, &self.ann, &idp, &idp.says(&self.s, &self.o, "ann@example.com", "Ann"));
        idp
    }
}

/// A new team with these people in it.
pub fn team(c: &Company, name: &str, people: &[&User]) -> String {
    let t = c.ann.send("POST", &c.at("/teams"), Some(json!({ "name": name }))).ok()["id"].as_str().unwrap().to_string();
    for u in people {
        assert_eq!(c.ann.send("PUT", &c.at(&format!("/teams/{t}/members/{}", u.id)), None).status, 204);
    }
    t
}

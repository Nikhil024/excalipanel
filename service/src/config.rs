//! What's set before it starts, by variables of the environment. `service/README.md` has a list.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Config {
    /// Where the database is.
    pub data: PathBuf,
    pub listen: SocketAddr,
    /// How browsers and the app reach it, without a `/` at the end.
    pub address: String,
    /// Who people sign in with. Without one nobody can.
    pub provider: Option<Provider>,
    /// Addresses of those who may make organizations. Empty for anybody who can sign in.
    pub founders: Vec<String>,
    pub backups: Option<PathBuf>,
    /// Addresses of those who run it. They look at what's proposed for all organizations. Without any, nothing can be.
    pub operators: Vec<String>,
    /// What sends mail. Without it invitations are passed on by hand.
    pub mail: Option<Arc<dyn crate::mail::Post>>,
    /// How often it's looked at whether somebody who listens still may.
    pub look: std::time::Duration,
    /// How many requests other programs have for each minute.
    pub limits: crate::keys::Limits,
    /// What's asked for suggestions of texts. Without it there are none.
    pub ai: Option<Arc<crate::suggest::Assistant>>,
    /// Where it's looked up whether a domain is somebody's.
    pub dns: Arc<dyn crate::joining::Dns>,
    /// The app for browsers, as `service/editor/build.sh` makes it. Without it nobody can edit in one, and it isn't offered.
    pub editor: Option<Arc<crate::browser::Editor>>,
    /// Where webhooks may be sent.
    pub outside: crate::outside::Outside,
}

#[derive(Clone)]
pub struct Provider {
    pub issuer: String,
    pub client: String,
    pub secret: String,
    /// What's on the button.
    pub name: String,
}

impl std::fmt::Debug for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        // it ends up in logs
        write!(f, "{} at {} as {}", self.name, self.issuer, self.client)
    }
}

impl Config {
    /// For tests, and to begin with.
    pub fn at(data: PathBuf, address: &str) -> Config {
        Config { data, listen: ([127, 0, 0, 1], 0).into(), address: address.trim_end_matches('/').into(), provider: None, founders: vec![], backups: None, operators: vec![], mail: None, look: std::time::Duration::from_secs(60), limits: Default::default(), ai: None, editor: None, dns: Arc::new(crate::joining::System), outside: Default::default() }
    }

    pub fn from_env(get: impl Fn(&str) -> Option<String>) -> Result<Config, String> {
        let get = |n: &str| get(&format!("EXCALIPANEL_{n}")).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let address = get("ADDRESS").ok_or("EXCALIPANEL_ADDRESS is missing: how people reach the server, such as https://diagrams.example.com")?;
        let web = address.starts_with("https://") || address.starts_with("http://");
        if !web || address.contains(['?', '#']) {
            return Err(format!("EXCALIPANEL_ADDRESS has to begin with https://, and {address} doesn't"));
        }
        let here = ["http://localhost", "http://127.0.0.1", "http://[::1]"].iter().any(|h| address.strip_prefix(h).is_some_and(|r| r.is_empty() || r.starts_with([':', '/'])));
        if address.starts_with("http://") && !here && get("INSECURE").as_deref() != Some("yes") {
            return Err("Without https anybody on the way can read along. Put a proxy with a certificate before it, or set EXCALIPANEL_INSECURE=yes if you're sure".into());
        }
        let listen = get("LISTEN").unwrap_or("127.0.0.1:8080".into());
        let provider = match (get("ISSUER"), get("CLIENT")) {
            (Some(issuer), Some(client)) => Some(Provider {
                name: get("PROVIDER").unwrap_or_else(|| issuer.split("://").last().unwrap_or(&issuer).split('/').next().unwrap_or_default().into()),
                secret: get("CLIENT_SECRET").unwrap_or_default(),
                issuer,
                client,
            }),
            (None, None) => None,
            _ => return Err("EXCALIPANEL_ISSUER and EXCALIPANEL_CLIENT are only of use together".into()),
        };
        let people = |n: &str| -> Vec<String> { get(n).map(|l| l.split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect()).unwrap_or_default() };
        let mail = match (get("SMTP"), get("MAIL_FROM")) {
            (Some(at), Some(from)) => {
                let signs_in = get("SMTP_USER").map(|u| (u, get("SMTP_PASSWORD").unwrap_or_default()));
                Some(Arc::new(crate::mail::Smtp::new(&at, signs_in, &from)?) as Arc<dyn crate::mail::Post>)
            }
            (None, None) => None,
            _ => return Err("EXCALIPANEL_SMTP and EXCALIPANEL_MAIL_FROM are only of use together".into()),
        };
        let limits = match get("API_LIMITS") {
            Some(l) => crate::keys::Limits::parse(&l).ok_or_else(|| format!("EXCALIPANEL_API_LIMITS has to be like read=600,write=180,import=10,export=30, and {l} isn't"))?,
            None => Default::default(),
        };
        let ai = match (get("AI"), get("AI_MODEL")) {
            (Some(at), Some(model)) => Some(Arc::new(crate::suggest::Assistant::new(&at, &model, &get("AI_KEY").unwrap_or_default())?)),
            (None, None) => None,
            _ => return Err("EXCALIPANEL_AI and EXCALIPANEL_AI_MODEL are only of use together".into()),
        };
        let inside = match get("WEBHOOKS_INSIDE") {
            Some(l) => crate::outside::Outside::parse(&l).ok_or_else(|| format!("EXCALIPANEL_WEBHOOKS_INSIDE has to be like https://hooks.internal,http://localhost:9000, and {l} isn't"))?,
            None => vec![],
        };
        let editor = get("EDITOR").map(|d| crate::browser::Editor::open(d.as_ref())).transpose()?.map(Arc::new);
        Ok(Config {
            editor,
            outside: crate::outside::Outside { inside, ..Default::default() },
            limits,
            ai,
            look: std::time::Duration::from_secs(60),
            data: get("DATA").unwrap_or("data".into()).into(),
            listen: listen.parse().map_err(|_| format!("EXCALIPANEL_LISTEN has to be like 127.0.0.1:8080, and {listen} isn't"))?,
            address: address.trim_end_matches('/').into(),
            provider,
            founders: people("FOUNDERS"),
            operators: people("OPERATORS"),
            mail,
            dns: Arc::new(crate::joining::System),
            backups: get("BACKUPS").map(Into::into),
        })
    }

    pub fn is_secure(&self) -> bool {
        self.address.starts_with("https://")
    }
}

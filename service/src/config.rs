//! What's set before it starts, by variables of the environment. `service/README.md` has a list.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Config {
    /// Where the database is, and what goes with it.
    pub data: PathBuf,
    /// Postgres, if the data is there instead of in a file.
    pub database: Option<crate::sql::Address>,
    pub listen: SocketAddr,
    /// How browsers and the app reach it, without a `/` at the end.
    pub address: String,
    /// Who people sign in with. Without one nobody can.
    pub provider: Option<Provider>,
    /// Whether people can have accounts that are kept here, with a password.
    pub accounts: bool,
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
    /// Who has the key that everything is encrypted with. Without one it isn't.
    pub key: Option<Arc<dyn crate::crypt::KeyService>>,
    /// How long it goes on if whoever has the key can't be reached. If they say no, it doesn't.
    pub key_grace: std::time::Duration,
    /// Certificates of whom to trust for signing in and for the key, if this computer doesn't.
    pub ca: Option<PathBuf>,
    /// Other names that lead here, besides that in `address`.
    pub names: Vec<String>,
    /// The proxies before the server, whose word counts for where somebody comes from. Any nearby if none are named.
    pub proxies: Vec<ipnet::IpNet>,
    /// A file that tells which address is in which country.
    pub countries: Option<PathBuf>,
    /// What organizations can choose and pay for, if whoever runs the server wants to be paid. Without it nothing has a limit.
    pub plans: Option<Arc<crate::plans::Offer>>,
    pub till: Arc<dyn crate::plans::Till>,
    /// Where the server stands, as whoever runs it says.
    pub place: Option<String>,
    /// Whether it's for one organization only.
    pub dedicated: bool,
    /// How many hours before an update people are told of it.
    pub notice: u32,
    /// What sends mail, for telling who gets something.
    pub mail_host: Option<String>,
    /// Where webhooks may be sent.
    pub outside: crate::outside::Outside,
    /// Where messages for Slack, Teams and Discord may be sent besides these themselves. Only to try them out.
    pub chats: crate::outside::Outside,
    /// Where clusters and the tiles of dashboards may be asked. Whoever lets webhooks go somewhere inside doesn't let it be read from there.
    pub asks: crate::outside::Outside,
    /// Where web pages of technologies are asked. Anybody who changes a landscape can do that, so there are no exceptions.
    pub web: crate::outside::Outside,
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

const GRACE: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// Reads `file:/run/secrets/excalipanel` or `vault:https://bao.example.com:8200/transit/excalipanel`.
pub fn key_service(k: &str, get: impl Fn(&str) -> Option<String>, ca: Option<&std::path::Path>) -> Result<Arc<dyn crate::crypt::KeyService>, String> {
    use crate::crypt::{InFile, Token, Transit};
    if let Some(p) = k.strip_prefix("file:") {
        return Ok(Arc::new(InFile(p.into())));
    }
    let Some(at) = k.strip_prefix("vault:") else { return Err(format!("EXCALIPANEL_KEY has to begin with file: or vault:, and {k} doesn't")) };
    let token = match (get("KEY_TOKEN"), get("KEY_TOKEN_FILE")) {
        (Some(t), None) => Token::Given(t.into()),
        (None, Some(p)) => Token::InFile(p.into()),
        _ => return Err("A key service needs EXCALIPANEL_KEY_TOKEN or EXCALIPANEL_KEY_TOKEN_FILE, and not both".into()),
    };
    Ok(Arc::new(Transit::new(at, token, ca)?))
}

impl Config {
    /// For tests, and to begin with.
    pub fn at(data: PathBuf, address: &str) -> Config {
        Config { data, database: None, listen: ([127, 0, 0, 1], 0).into(), address: address.trim_end_matches('/').into(), provider: None, accounts: false, founders: vec![], backups: None, operators: vec![], mail: None, look: std::time::Duration::from_secs(60), limits: Default::default(), ai: None, editor: None, dns: Arc::new(crate::joining::System), outside: Default::default(), chats: Default::default(), asks: Default::default(), web: Default::default(), key: None, key_grace: GRACE, ca: None, place: None, dedicated: false, notice: 48, mail_host: None, names: vec![], proxies: vec![], countries: None, plans: None, till: Arc::new(crate::plans::Sandbox) }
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
        let inside = |n: &str| match get(n) {
            Some(l) => crate::outside::Outside::parse(&l).map(|inside| crate::outside::Outside { inside, ..Default::default() }).ok_or_else(|| format!("EXCALIPANEL_{n} has to be like https://hooks.internal,http://localhost:9000, and {l} isn't")),
            None => Ok(Default::default()),
        };
        let editor = get("EDITOR").map(|d| crate::browser::Editor::open(d.as_ref())).transpose()?.map(Arc::new);
        let ca: Option<PathBuf> = get("CA").map(Into::into);
        let key = match get("KEY") {
            None => None,
            Some(k) => Some(key_service(&k, get, ca.as_deref())?),
        };
        let database = get("DATABASE").map(|d| crate::sql::Address::read(&d, ca.as_deref()).map_err(|e| format!("EXCALIPANEL_DATABASE: {e}"))).transpose()?;
        let key_grace = match get("KEY_GRACE") {
            None => GRACE,
            Some(m) => std::time::Duration::from_secs(60 * m.parse::<u64>().ok().filter(|m| *m <= 7 * 24 * 60).ok_or("EXCALIPANEL_KEY_GRACE is in minutes, a week at most")?),
        };
        Ok(Config {
            editor,
            key,
            key_grace,
            ca,
            plans: match (get("PLANS"), get("BILLING").as_deref()) {
                (None, None) => None,
                (Some(p), Some("sandbox")) => {
                    let text = std::fs::read_to_string(&p).map_err(|e| format!("EXCALIPANEL_PLANS: {p} can't be read: {e}"))?;
                    Some(Arc::new(crate::plans::Offer::read(&text).map_err(|e| format!("EXCALIPANEL_PLANS: {p} can't be used: {e}"))?))
                }
                _ => return Err("EXCALIPANEL_PLANS needs EXCALIPANEL_BILLING=sandbox, which takes play money. There's nothing yet that takes real one".into()),
            },
            till: Arc::new(crate::plans::Sandbox),
            place: get("PLACE"),
            countries: get("COUNTRIES").map(Into::into),
            names: people("NAMES"),
            proxies: get("PROXIES").unwrap_or_default().split(',').map(str::trim).filter(|p| !p.is_empty())
                .map(|p| p.parse::<ipnet::IpNet>().ok().or_else(|| p.parse::<std::net::IpAddr>().ok().map(Into::into)).ok_or_else(|| format!("EXCALIPANEL_PROXIES has to be like 172.31.250.0/24,10.0.0.1, and {p} isn't")))
                .collect::<Result<_, _>>()?,
            dedicated: match get("DEDICATED").as_deref() {
                None | Some("no") => false,
                Some("yes") => true,
                _ => return Err("EXCALIPANEL_DEDICATED is yes or no".into()),
            },
            notice: get("NOTICE_HOURS").map_or(Ok(48), |n| n.parse::<u32>().ok().filter(|n| *n <= 24 * 90).ok_or("EXCALIPANEL_NOTICE_HOURS is a number of hours, 2160 at most"))?,
            mail_host: get("SMTP").map(|s| s.rsplit_once(':').map_or(s.clone(), |h| h.0.into())),
            outside: inside("WEBHOOKS_INSIDE")?,
            chats: inside("CHATS_ELSEWHERE")?,
            asks: inside("ASKS_INSIDE")?,
            web: Default::default(),
            limits,
            ai,
            look: std::time::Duration::from_secs(60),
            data: get("DATA").unwrap_or("data".into()).into(),
            database,
            listen: listen.parse().map_err(|_| format!("EXCALIPANEL_LISTEN has to be like 127.0.0.1:8080, and {listen} isn't"))?,
            address: address.trim_end_matches('/').into(),
            accounts: match get("ACCOUNTS").as_deref() {
                // somebody has to get in somehow
                None => provider.is_none(),
                Some("yes") => true,
                Some("no") => false,
                _ => return Err("EXCALIPANEL_ACCOUNTS is yes or no".into()),
            },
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

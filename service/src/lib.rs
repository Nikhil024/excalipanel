//! A server for landscapes that several people work on. `docs/architecture/sharing.md` tells what it promises.

pub mod accounts;
pub mod activity;
pub mod api;
pub mod asked;
pub mod assistants;
pub mod audit;
pub mod backups;
pub mod boards;
pub mod broken;
pub mod browser;
pub mod chat;
pub mod comments;
pub mod config;
pub mod copies;
pub mod crypt;
pub mod dashboards;
pub mod delivery;
pub mod digests;
pub mod doors;
pub mod error;
pub mod following;
pub mod hooks;
pub mod hub;
pub mod identity;
pub mod invites;
pub mod jobs;
pub mod joining;
pub mod keys;
pub mod library;
pub mod mail;
pub mod mcp;
pub mod memories;
pub mod moving;
pub mod links;
pub mod logs;
pub mod orgs;
pub mod outside;
pub mod pages;
pub mod pins;
pub mod place;
pub mod plans;
pub mod policy;
pub mod recap;
pub mod record;
pub mod releases;
pub mod request;
pub mod reviews;
pub mod running;
pub mod saml;
pub mod secrets;
pub mod shown;
mod shown_written;
pub mod sql;
pub mod sso;
pub mod store;
pub mod stream;
pub mod suggest;
pub mod team_access;
pub mod teams;
pub mod v1;
pub mod viewer;
pub mod webpage;
pub mod work;

pub use error::{Error, Result};

use excalidraw_rs::architecture::Id;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// Everything that runs, for whoever answers a request.
pub struct Service {
    pub config: config::Config,
    pub store: Arc<store::Store>,
    pub hub: hub::Hub,
    /// The boards that somebody has open, and what links to some show.
    pub boards: boards::Hub,
    pub board_gate: Arc<links::Gate>,
    pub identity: identity::Identity,
    pub accounts: accounts::Accounts,
    pub meters: keys::Meters,
    pub asked: v1::Asked,
    /// Whoever is on the way to an identity provider of an organization.
    pub flows: sso::Flows,
    pub audited: audit::Lately,
    /// Whether the key of the data can still be had.
    pub watch: crypt::Watch,
    pub hosts: doors::Hosts,
    pub countries: doors::Countries,
    _in_use: crypt::Alone,
    /// In milliseconds since 1970. Another one in tests.
    pub clock: Clock,
}

pub type Clock = Arc<dyn Fn() -> i64 + Send + Sync>;

pub fn real_clock() -> Clock {
    Arc::new(excalidraw_rs::model::now_ms)
}

impl Service {
    pub fn open(config: config::Config, clock: Clock) -> Result<Arc<Service>> {
        // a small file can become an image that takes all memory
        excalidraw_rs::raster::MOST_DOTS.store(shown::MOST_DOTS, std::sync::atomic::Ordering::Relaxed);
        Service::made(config, clock, true)
    }

    /// For a command that's run next to a server. It does what it's told, and nothing of what a server does when it begins.
    pub fn beside(config: config::Config, clock: Clock) -> Result<Arc<Service>> {
        Service::made(config, clock, false)
    }

    fn made(config: config::Config, clock: Clock, begins: bool) -> Result<Arc<Service>> {
        if config.database.is_some() {
            return Service::in_postgres(config, clock, begins);
        }
        let at = config.data.join("server.db");
        if begins && let Ok(_alone) = crypt::alone(&config.data) {
            // nobody else is there, so whatever is left was cut off
            backups::finish_going_back(&config.data, config.key.as_deref(), clock())?;
            crypt::tidy(&config.data);
        }
        let _in_use = crypt::in_use(&config.data)?;
        if let Ok(m) = std::fs::read_to_string(config.data.join(moving::MOVED)) {
            let to = serde_json::from_str::<serde_json::Value>(&m).ok().and_then(|v| v["to"].as_str().map(String::from)).unwrap_or("Postgres".into());
            return Err(Error::Conflict(format!("The data was moved to {to}, so what's in {} is old. Set EXCALIPANEL_DATABASE. If you mean to go on with the old one, delete {}", at.display(), config.data.join(moving::MOVED).display())));
        }
        if !begins && crypt::is_plain(&at)?.is_none() {
            return Err(Error::Bad(format!("There's no data in {}", config.data.display())));
        }
        let (store, why) = match (&config.key, crypt::is_plain(&at)?) {
            (None, Some(false)) => return Err(Error::Broken(format!("{} is encrypted. Set EXCALIPANEL_KEY to what has its key", at.display()))),
            (Some(_), Some(true)) => return Err(Error::Broken(format!("{} isn't encrypted yet, although there's an EXCALIPANEL_KEY. Do that with: excalipanel-server encrypt", at.display()))),
            (None, _) => (store::Store::open(&at, None)?, None),
            // a new one is encrypted from its first byte
            (Some(by), None) => (store::Store::open(&at, Some(crypt::new_key(&at, by.as_ref(), clock())?))?, None),
            (Some(by), Some(false)) => match crypt::keys_of(&at, by.as_ref()) {
                Ok(_) => (store::Store::open(&at, crypt::for_server(&config.data, Some(by.as_ref()), clock())?)?, None),
                // it's there to tell that, and goes on by itself once the key is there
                Err(t) => (store::Store::shut(&at, None)?, Some(t.why().to_string())),
            },
        };
        Service::with(config, clock, begins, store, why, _in_use)
    }

    /// The same with the data in Postgres. The folder still has what goes with it: the key of backups, what secrets of webhooks are made of, and copies.
    fn in_postgres(config: config::Config, clock: Clock, begins: bool) -> Result<Arc<Service>> {
        let at = config.data.join(crypt::POSTGRES);
        if begins && let Ok(_alone) = crypt::alone(&config.data) {
            crypt::tidy(&config.data);
        }
        let _in_use = crypt::in_use(&config.data)?;
        let (db, by) = (config.database.as_ref().ok_or(Error::NotFound)?, config.key.as_deref());
        let how = if begins { sql::How::Server } else { sql::How::Beside };
        let trouble = by.filter(|_| crypt::key_file(&at).exists()).and_then(|by| crypt::keys_of(&at, by).err());
        let (store, why) = match trouble {
            None => (store::Store::open_in(db, how, &at, crypt::of_postgres(&config.data, by, clock())?)?, None),
            Some(t) => (store::Store::shut(&at, Some(db))?, Some(t.why().to_string())),
        };
        Service::with(config, clock, begins, store, why, _in_use)
    }

    fn with(config: config::Config, clock: Clock, begins: bool, store: store::Store, why: Option<String>, _in_use: crypt::Alone) -> Result<Arc<Service>> {
        let store = Arc::new(store);
        let hub = hub::Hub::new(store.clone(), clock.clone());
        let identity = identity::Identity::new(&config);
        let accounts = accounts::Accounts::new(config.accounts);
        let s = Service { boards: Default::default(), board_gate: Default::default(), hub, store, identity, accounts, clock, config, _in_use, meters: Default::default(), asked: Default::default(), flows: Default::default(), audited: Default::default(), watch: Default::default(), hosts: Default::default(), countries: Default::default() };
        s.has_key_since(s.now(), why);
        if begins && !s.store.is_locked() {
            s.begin()?;
        }
        Ok(Arc::new(s))
    }

    /// What's done once the data can be read, before anybody else does something with it.
    fn begin(&self) -> Result<()> {
        // whoever began with a weekly version before this server was started never finished it
        self.store.db().execute("DELETE FROM due WHERE done = 0", [])?;
        v1::jobs::after_restart(&self.store, self.now())?;
        self.note_version()?;
        // what's told of a change is written where the settings aren't known
        self.store.db().execute("INSERT INTO about (key, value) VALUES ('address', ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value", [&self.config.address])?;
        self.look_at_plans()?;
        recap::begins(&self.store.db(), self.now())?;
        reviews::begins(&self.store)?;
        if let Err(e) = self.look_at_doors() {
            eprintln!("{e}");
        }
        Ok(())
    }

    pub fn now(&self) -> i64 {
        (self.clock)()
    }
}

/// Something nobody can guess, to be put into an address or a header.
pub fn secret() -> String {
    use base64::Engine;
    let bytes: [u8; 32] = rand::random();
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

/// What's kept of a secret. From this nobody gets back to it.
pub fn print_of(secret: &str) -> String {
    hex(&Sha256::digest(secret.as_bytes()))
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn new_id() -> Id {
    excalidraw_rs::model::new_id()
}

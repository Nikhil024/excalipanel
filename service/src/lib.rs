//! A server for landscapes that several people work on. `docs/architecture/sharing.md` tells what it promises.

pub mod activity;
pub mod api;
pub mod asked;
pub mod assistants;
pub mod audit;
pub mod backups;
pub mod browser;
pub mod comments;
pub mod config;
pub mod copies;
pub mod error;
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
pub mod links;
pub mod logs;
pub mod orgs;
pub mod outside;
pub mod pages;
pub mod policy;
pub mod request;
pub mod saml;
pub mod shown;
pub mod sso;
pub mod store;
pub mod stream;
pub mod suggest;
pub mod teams;
pub mod v1;
pub mod viewer;

pub use error::{Error, Result};

use excalidraw_rs::architecture::Id;
use sha2::{Digest, Sha256};
use std::sync::Arc;

/// Everything that runs, for whoever answers a request.
pub struct Service {
    pub config: config::Config,
    pub store: Arc<store::Store>,
    pub hub: hub::Hub,
    pub identity: identity::Identity,
    pub meters: keys::Meters,
    pub asked: v1::Asked,
    /// Whoever is on the way to an identity provider of an organization.
    pub flows: sso::Flows,
    pub audited: audit::Lately,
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
        let store = Arc::new(store::Store::open(&config.data.join("server.db"))?);
        // whoever began with a weekly version before this server was started never finished it
        store.db().execute("DELETE FROM due WHERE done = 0", [])?;
        v1::jobs::after_restart(&store, clock())?;
        let hub = hub::Hub::new(store.clone(), clock.clone());
        let identity = identity::Identity::new(&config);
        Ok(Arc::new(Service { hub, store, identity, clock, config, meters: Default::default(), asked: Default::default(), flows: Default::default(), audited: Default::default() }))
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

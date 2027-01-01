//! Keeping everything that's written encrypted (E05). What encrypts the database is a key made here, and that key is only kept as it was
//! encrypted by another one, which stays with a key service or in a file somewhere else. Whoever can turn that one off can turn off this server.
//!
//! If the key can't be had, nothing is read and nothing is written, least of all in plain text. The server then waits for it, and tells
//! whoever asks. `docs/architecture/encryption.md` has who's responsible for what.

use crate::error::{Error, Result};
use crate::store::digest;
use crate::{Service, new_id};
use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as B64;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use zeroize::Zeroizing;

/// What the database is encrypted with. It's never written down, never shown, and wiped when it's not needed any more.
#[derive(Clone, PartialEq)]
pub struct DataKey(Zeroizing<[u8; 32]>);

impl std::fmt::Debug for DataKey {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("a key")
    }
}

impl DataKey {
    pub fn new() -> DataKey {
        DataKey(Zeroizing::new(rand::random()))
    }

    fn read(b: &[u8]) -> Option<DataKey> {
        Some(DataKey(Zeroizing::new(b.try_into().ok()?)))
    }

    /// One for something else, made from what's secret already.
    pub(crate) fn of(secret: [u8; 32]) -> DataKey {
        DataKey(Zeroizing::new(secret))
    }

    /// As SQLCipher takes it: 32 bytes as they are, and no password to be made into some.
    pub(crate) fn pragma(&self) -> Zeroizing<String> {
        Zeroizing::new(format!("\"x'{}'\"", *Zeroizing::new(crate::hex(&self.0[..]))))
    }

    /// Encrypts something that isn't in the database. `name` is what it is, so that nothing is taken for something else.
    pub fn seal(&self, name: &str, plain: &[u8]) -> String {
        let nonce: [u8; 12] = rand::random();
        let c = Aes256Gcm::new_from_slice(&self.0[..]).expect("it's 32 bytes");
        let sealed = c.encrypt(&Nonce::from(nonce), Payload { msg: plain, aad: name.as_bytes() }).expect("it's short");
        B64.encode([&nonce[..], &sealed].concat())
    }

    pub fn unseal(&self, name: &str, sealed: &str) -> Option<Zeroizing<Vec<u8>>> {
        let b = B64.decode(sealed.trim()).ok()?;
        let (nonce, sealed) = b.split_at_checked(12)?;
        let nonce: [u8; 12] = nonce.try_into().ok()?;
        let c = Aes256Gcm::new_from_slice(&self.0[..]).expect("it's 32 bytes");
        c.decrypt(&Nonce::from(nonce), Payload { msg: sealed, aad: name.as_bytes() }).ok().map(Zeroizing::new)
    }
}

impl Default for DataKey {
    fn default() -> Self {
        DataKey::new()
    }
}

/// Why a key can't be had.
#[derive(Clone, Debug, PartialEq)]
pub enum Trouble {
    /// Whoever has it can't be reached, or isn't ready. That can pass by itself.
    Away(String),
    /// Whoever has it says no: it was turned off, deleted, or isn't for this server.
    Refused(String),
}

impl Trouble {
    pub fn why(&self) -> &str {
        match self {
            Trouble::Away(w) | Trouble::Refused(w) => w,
        }
    }
}

impl From<Trouble> for Error {
    fn from(t: Trouble) -> Self {
        Error::Broken(format!("the key of the data: {}", t.why()))
    }
}

type Had<T> = std::result::Result<T, Trouble>;

/// Whoever has the key that encrypts the key.
pub trait KeyService: Send + Sync + std::fmt::Debug {
    /// What it is and where, without anything secret.
    fn about(&self) -> String;
    fn wrap(&self, k: &DataKey) -> Had<String>;
    fn unwrap(&self, wrapped: &str) -> Had<DataKey>;
    /// Encrypts it with the newest version of its key.
    fn wrap_again(&self, wrapped: &str) -> Had<String> {
        self.wrap(&self.unwrap(wrapped)?)
    }
    /// The server it's asked for at, if that's another one.
    fn host(&self) -> Option<String> {
        None
    }
    /// Makes that whoever asks may go on asking.
    fn renew(&self) {}
}

// ------------------------------------------------------------------------ a file

/// Keys in a file that isn't with the data, such as on a stick or a secret of Docker: one in each line, the newest first.
#[derive(Debug)]
pub struct InFile(pub PathBuf);

impl InFile {
    fn keys(&self) -> Had<Vec<DataKey>> {
        let mut text = Zeroizing::new(String::new());
        let done = std::fs::File::open(&self.0).and_then(|f| f.take(64 << 10).read_to_string(&mut text));
        done.map_err(|e| Trouble::Refused(format!("{} can't be read: {e}", self.0.display())))?;
        let keys: Vec<DataKey> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| B64.decode(l).ok().map(Zeroizing::new).and_then(|b| DataKey::read(&b)))
            .collect::<Option<_>>().ok_or_else(|| Trouble::Refused(format!("{} has something in it that isn't a key", self.0.display())))?;
        if keys.is_empty() { Err(Trouble::Refused(format!("there's no key in {}", self.0.display()))) } else { Ok(keys) }
    }

}

/// Puts a new key into a file, as the first one. Those before stay for what they were used for.
pub fn new_key_file(at: &Path) -> Result<()> {
    let old = match std::fs::read_to_string(at) {
        Ok(t) => {
            InFile(at.into()).keys()?;
            Zeroizing::new(t)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Zeroizing::default(),
        Err(e) => return Err(e.into()),
    };
    let new = Zeroizing::new(B64.encode(&DataKey::new().0[..]));
    put(at, &Zeroizing::new(format!("{}\n{}", *new, *old)))
}

fn mark(k: &DataKey) -> String {
    digest(&k.0[..])[..12].into()
}

impl KeyService for InFile {
    fn about(&self) -> String {
        format!("a file, {}", self.0.display())
    }

    fn wrap(&self, k: &DataKey) -> Had<String> {
        let first = self.keys()?.swap_remove(0);
        Ok(format!("file:{}:{}", mark(&first), first.seal("data key", &k.0[..])))
    }

    fn unwrap(&self, wrapped: &str) -> Had<DataKey> {
        let not = || Trouble::Refused(format!("{} doesn't have the key that this was made with", self.0.display()));
        let (which, sealed) = wrapped.strip_prefix("file:").and_then(|w| w.split_once(':')).ok_or_else(not)?;
        let k = self.keys()?.into_iter().find(|k| mark(k) == which).ok_or_else(not)?;
        k.unseal("data key", sealed).and_then(|b| DataKey::read(&b)).ok_or_else(not)
    }
}

// ------------------------------------------------------------------- a key service

/// The transit engine of OpenBao or HashiCorp Vault. The key never leaves it.
pub struct Transit {
    /// Up to where `/v1/` begins.
    at: String,
    mount: String,
    name: String,
    token: Token,
    agent: ureq::Agent,
}

/// Read anew each time if it's in a file, as whoever puts it there may change it.
#[derive(Clone)]
pub enum Token {
    Given(Zeroizing<String>),
    InFile(PathBuf),
}

impl std::fmt::Debug for Transit {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.about())
    }
}

impl Transit {
    /// Reads `https://bao.example.com:8200/transit/excalipanel`: the server, the engine, and what the key is called.
    pub fn new(address: &str, token: Token, ca: Option<&Path>) -> std::result::Result<Transit, String> {
        let bad = || format!("EXCALIPANEL_KEY has to be like vault:https://bao.example.com:8200/transit/excalipanel, and {address} isn't");
        let u = url::Url::parse(address).map_err(|_| bad())?;
        let host = u.host_str().unwrap_or_default();
        // a name without a dot is of a computer or container right next to this one
        let near = !host.contains('.') && !host.contains(':') || ["127.0.0.1", "[::1]"].contains(&host);
        if host.is_empty() || !(u.scheme() == "https" || u.scheme() == "http" && near) || !u.username().is_empty() || u.password().is_some() || u.query().is_some() {
            return Err(bad());
        }
        let path = u.path().trim_matches('/');
        let (mount, name) = path.rsplit_once('/').filter(|(m, n)| !m.is_empty() && !n.is_empty()).ok_or_else(bad)?;
        let config = ureq::Agent::config_builder().http_status_as_error(false).max_redirects(0).timeout_global(Some(Duration::from_secs(10))).tls_config(tls(ca)?);
        Ok(Transit { at: u.origin().ascii_serialization(), mount: mount.into(), name: name.into(), token, agent: config.build().into() })
    }

    fn ask(&self, path: &str, body: Value) -> Had<Value> {
        let token = match &self.token {
            Token::Given(t) => t.clone(),
            Token::InFile(p) => Zeroizing::new(std::fs::read_to_string(p).map_err(|e| Trouble::Refused(format!("{} can't be read: {e}", p.display())))?),
        };
        let done = self.agent.post(format!("{}/v1/{path}", self.at)).header("x-vault-token", token.trim()).send_json(body);
        let mut a = done.map_err(|e| Trouble::Away(format!("{} can't be reached: {e}", self.at)))?;
        let status = a.status().as_u16();
        let v: Value = a.body_mut().with_config().limit(64 << 10).read_json().unwrap_or_default();
        let said = || v["errors"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ").chars().take(200).collect::<String>();
        match status {
            200 | 204 => Ok(v["data"].clone()),
            // sealed, in standby, starting, or with too much to do
            429 | 500.. => Err(Trouble::Away(format!("{} isn't ready: {status} {}", self.at, said()))),
            _ => Err(Trouble::Refused(format!("{} says no: {status} {}", self.at, said()))),
        }
    }

    fn text(&self, what: &str, body: Value, field: &str) -> Had<Zeroizing<String>> {
        let v = self.ask(&format!("{}/{what}/{}", self.mount, self.name), body)?;
        v[field].as_str().map(|s| Zeroizing::new(s.to_string())).ok_or_else(|| Trouble::Away(format!("{} answered with something else", self.at)))
    }
}

impl KeyService for Transit {
    fn about(&self) -> String {
        format!("{} at {}/{}", self.name, self.at, self.mount)
    }

    fn wrap(&self, k: &DataKey) -> Had<String> {
        let plain = Zeroizing::new(B64.encode(&k.0[..]));
        self.text("encrypt", json!({ "plaintext": plain.as_str() }), "ciphertext").map(|s| s.to_string())
    }

    fn unwrap(&self, wrapped: &str) -> Had<DataKey> {
        let plain = self.text("decrypt", json!({ "ciphertext": wrapped }), "plaintext")?;
        let b = B64.decode(plain.as_bytes()).ok().map(Zeroizing::new);
        b.and_then(|b| DataKey::read(&b)).ok_or_else(|| Trouble::Refused(format!("{} gave something that isn't a key of this server", self.at)))
    }

    fn wrap_again(&self, wrapped: &str) -> Had<String> {
        // the key itself isn't even seen here
        self.text("rewrap", json!({ "ciphertext": wrapped }), "ciphertext").map(|s| s.to_string())
    }

    fn host(&self) -> Option<String> {
        self.at.split("://").last().map(Into::into)
    }

    fn renew(&self) {
        // one that can't be renewed is good for as long as it is
        let _ = self.ask("auth/token/renew-self", json!({}));
    }
}

/// Who's trusted for what's asked for elsewhere: whom this computer trusts, or only whoever is in a file.
pub(crate) fn tls(ca: Option<&Path>) -> std::result::Result<ureq::tls::TlsConfig, String> {
    let roots = match ca {
        None => ureq::tls::RootCerts::PlatformVerifier,
        Some(p) => {
            let all = authorities(p)?;
            ureq::tls::RootCerts::Specific(Arc::new(all.iter().map(|d| ureq::tls::Certificate::from_der(d).to_owned()).collect()))
        }
    };
    Ok(ureq::tls::TlsConfig::builder().root_certs(roots).build())
}

/// The certificates in a file.
pub(crate) fn authorities(p: &Path) -> std::result::Result<Vec<Vec<u8>>, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("EXCALIPANEL_CA: {} can't be read: {e}", p.display()))?;
    let all: Option<Vec<Vec<u8>>> = text.split("-----BEGIN CERTIFICATE-----").skip(1).map(|c| B64.decode(c.split("-----END").next()?.split_whitespace().collect::<String>()).ok()).collect();
    all.filter(|a| !a.is_empty()).ok_or_else(|| format!("EXCALIPANEL_CA: there's no certificate in {}", p.display()))
}

// --------------------------------------------------------------- what's next to a database

/// What's kept of the key of a database, in a file next to it.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Kept {
    format: u32,
    /// Who can open it, for people who find it.
    service: String,
    made: i64,
    /// The key as it's encrypted. There are two while the database is given another one, as it's not known then which one it has.
    keys: Vec<String>,
}

pub fn key_file(db: &Path) -> PathBuf {
    let mut n = db.as_os_str().to_owned();
    n.push(".key");
    n.into()
}

/// Whether a database can be read by anybody. Nothing if there's none.
pub fn is_plain(db: &Path) -> Result<Option<bool>> {
    let mut first = [0; 16];
    match std::fs::File::open(db) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
        Ok(mut f) => Ok(match f.read_exact(&mut first) {
            Ok(()) => Some(&first == b"SQLite format 3\0"),
            // it was only begun
            Err(_) => None,
        }),
    }
}

/// Puts a small file into its place at once, whole or not at all, and only for this user.
fn put(at: &Path, text: &str) -> Result<()> {
    use std::io::Write;
    let new = at.with_extension(format!("{}.half", new_id()));
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(&new)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    std::fs::rename(&new, at)?;
    #[cfg(unix)]
    if let Some(d) = at.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::File::open(d)?.sync_all()?;
    }
    Ok(())
}

fn kept(db: &Path) -> Had<Kept> {
    let at = key_file(db);
    let text = std::fs::read_to_string(&at).map_err(|e| Trouble::Refused(format!("{} can't be read, and without it nobody can open {}: {e}", at.display(), db.display())))?;
    serde_json::from_str(&text).map_err(|_| Trouble::Refused(format!("{} is damaged", at.display())))
}

fn keep(db: &Path, by: &dyn KeyService, keys: Vec<String>, now: i64) -> Result<()> {
    let k = Kept { format: 1, service: by.about(), made: now, keys };
    put(&key_file(db), &(serde_json::to_string_pretty(&k)? + "\n"))
}

/// The keys that a database may have, the most likely first.
pub fn keys_of(db: &Path, by: &dyn KeyService) -> Had<Vec<DataKey>> {
    kept(db)?.keys.iter().map(|w| by.unwrap(w)).collect()
}

/// A new key for a database that's about to be made. If there's one already, it could still be of use to something, so it's put aside.
pub fn new_key(db: &Path, by: &dyn KeyService, now: i64) -> Result<DataKey> {
    let at = key_file(db);
    if at.exists() {
        let mut aside = at.clone().into_os_string();
        aside.push(format!(".unused-{}", new_id()));
        std::fs::rename(&at, aside)?;
    }
    let k = DataKey::new();
    keep(db, by, vec![by.wrap(&k)?], now)?;
    Ok(k)
}

/// What opens a database: nothing if it's plain, and else its key. It doesn't matter then what's been set, as only one of the two can work.
pub fn for_file(db: &Path, by: Option<&dyn KeyService>) -> Result<Option<DataKey>> {
    match is_plain(db)? {
        None => Err(Error::Broken(format!("{} isn't there, or it's no database", db.display()))),
        Some(true) => Ok(None),
        Some(false) => {
            let by = by.ok_or_else(|| Error::Broken(format!("{} is encrypted. Set EXCALIPANEL_KEY to what has its key", db.display())))?;
            for k in keys_of(db, by)? {
                if fits(db, &k)? {
                    return Ok(Some(k));
                }
            }
            Err(Error::Broken(format!("{} has another key than the one next to it", db.display())))
        }
    }
}

/// Whether a key is the one of a database. If something was cut off while it was written, SQLite has to mend that first, for which it has to write.
fn fits(db: &Path, k: &DataKey) -> Result<bool> {
    let wrong = |e: &Error| matches!(e, Error::Broken(m) if m.ends_with(crate::store::ANOTHER_KEY));
    match crate::store::connect(db, Some(k), true) {
        Ok(_) => Ok(true),
        Err(e) if wrong(&e) => Ok(false),
        Err(_) => match crate::store::connect(db, Some(k), false) {
            Ok(_) => Ok(true),
            Err(e) if wrong(&e) => Ok(false),
            Err(e) => Err(e),
        },
    }
}

/// What opens the database of a server. Whatever was cut off before is brought to an end first: of two keys only the right one stays, and what
/// belongs to it is encrypted with that.
pub fn for_server(data: &Path, by: Option<&dyn KeyService>, now: i64) -> Result<Option<DataKey>> {
    let at = data.join("server.db");
    let k = for_file(&at, by)?;
    if let (Some(k), Some(by)) = (&k, by) {
        let all = kept(&at)?.keys;
        let known = keys_of(&at, by)?;
        hooks_file(data, &known, Some(k), now)?;
        if all.len() > 1 {
            let right = all.into_iter().zip(&known).find(|(_, x)| *x == k).map(|x| x.0).ok_or_else(|| Error::Broken("the key was changed meanwhile".into()))?;
            keep(&at, by, vec![right], now)?;
        }
    }
    Ok(k)
}

/// What the file with the key goes by if the data is in Postgres. The key is for backups then, and for what secrets of webhooks are made of. What's in
/// Postgres isn't encrypted with it.
pub const POSTGRES: &str = "postgres";

/// That key, made if there's none yet. Two are there if it was being changed, and until that was done it was the first.
pub fn of_postgres(data: &Path, by: Option<&dyn KeyService>, now: i64) -> Result<Option<DataKey>> {
    let at = data.join(POSTGRES);
    let Some(by) = by else {
        return if key_file(&at).exists() { Err(Error::Broken(format!("Backups and secrets of webhooks are encrypted, as {} tells. Set EXCALIPANEL_KEY to what has its key, or end that with it: excalipanel-server decrypt", key_file(&at).display()))) } else { Ok(None) };
    };
    if !key_file(&at).exists() {
        let k = new_key(&at, by, now)?;
        hooks_file(data, &[], Some(&k), now)?;
        return Ok(Some(k));
    }
    let known = keys_of(&at, by)?;
    let first = known.first().ok_or_else(|| Error::Broken(format!("there's no key in {}", key_file(&at).display())))?;
    hooks_file(data, &known, Some(first), now)?;
    if known.len() > 1 {
        keep(&at, by, kept(&at)?.keys.into_iter().take(1).collect(), now)?;
    }
    Ok(Some(first.clone()))
}

/// Gives backups from now on another key, with Postgres. Those from before keep theirs.
pub fn new_key_with_postgres(data: &Path, by: &dyn KeyService, now: i64) -> Result<()> {
    let _alone = alone(data)?;
    let at = data.join(POSTGRES);
    let old = of_postgres(data, Some(by), now)?.unwrap_or_default();
    let new = DataKey::new();
    let wrapped = [by.wrap(&new)?, by.wrap(&old)?];
    keep(&at, by, wrapped.to_vec(), now)?;
    of_postgres(data, Some(by), now)?;
    Ok(())
}

/// Has backups be plain from now on, with Postgres.
pub fn no_key_with_postgres(data: &Path, by: &dyn KeyService, now: i64) -> Result<()> {
    let _alone = alone(data)?;
    let at = data.join(POSTGRES);
    if !key_file(&at).exists() {
        return Err(Error::Bad("Backups aren't encrypted.".into()));
    }
    let k = of_postgres(data, Some(by), now)?;
    hooks_file(data, k.as_slice(), None, now)?;
    std::fs::remove_file(key_file(&at))?;
    Ok(())
}

/// Has a copy bring along whatever opens it.
pub(crate) fn copy_key(from: &Path, to: &Path) -> Result<()> {
    put(&key_file(to), &(serde_json::to_string_pretty(&kept(from)?)? + "\n"))
}

/// Every database in some folders that has a key next to it: that of the server, backups, and copies of any other kind.
pub fn with_keys<'a>(folders: impl IntoIterator<Item = &'a Path>) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = folders.into_iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|f| f.path())
        .filter_map(|p| p.to_str()?.strip_suffix(".key").map(PathBuf::from)).filter(|p| p.extension().is_some_and(|e| e == "db") && p.exists() || p.file_name().is_some_and(|n| n == POSTGRES)).collect();
    all.sort();
    all
}

/// Has the keys of databases be encrypted by the newest version of a key, or by another service. Gives how many that were.
pub fn wrap_again(all: &[PathBuf], by: &dyn KeyService, to: Option<&dyn KeyService>, now: i64) -> Result<usize> {
    let mut new = vec![];
    for db in all {
        let k = kept(db)?;
        let keys = k.keys.iter().map(|w| match to {
            Some(to) => to.wrap(&by.unwrap(w)?),
            None => by.wrap_again(w),
        }).collect::<Had<Vec<_>>>()?;
        new.push((db, keys));
    }
    // none of them before it's known that all of them can be
    for (db, keys) in &new {
        keep(db, to.unwrap_or(by), keys.clone(), now)?;
    }
    Ok(new.len())
}

// ------------------------------------------------------------------ while it's stopped

/// Nobody else uses the data for as long as this is there.
pub struct Alone(#[allow(dead_code)] std::fs::File);

fn lock_file(data: &Path) -> Result<std::fs::File> {
    excalidraw_rs::app::private_dir(data)?;
    Ok(std::fs::OpenOptions::new().create(true).truncate(false).write(true).read(true).open(data.join("server.lock"))?)
}

/// For a server that runs. Two of them don't hinder each other.
pub fn in_use(data: &Path) -> Result<Alone> {
    let f = lock_file(data)?;
    f.try_lock_shared().map_err(|_| Error::Conflict(format!("{} is being changed as a whole just now. Start the server once that's done.", data.display())))?;
    Ok(Alone(f))
}

pub fn alone(data: &Path) -> Result<Alone> {
    let f = lock_file(data)?;
    f.try_lock().map_err(|_| Error::Conflict("The server is running. Stop it first.".into()))?;
    Ok(Alone(f))
}

const HOOKS: &str = "webhooks.key";

/// The file with what secrets of webhooks are made of, as it's to be from now on. One that nobody can open doesn't hold up anything: it's put
/// aside, and webhooks need new secrets.
pub(crate) fn hooks_file(data: &Path, was: &[DataKey], new: Option<&DataKey>, now: i64) -> Result<()> {
    let at = data.join(HOOKS);
    let Ok(b) = std::fs::read(&at).map(Zeroizing::new) else { return Ok(()) };
    if new.is_some() == b.starts_with(SEALED.as_bytes()) && opened(&b, new.map(std::slice::from_ref).unwrap_or_default()).is_some() {
        return Ok(());
    }
    match opened(&b, was) {
        Some(plain) => put(&at, &closed(&plain, new)?),
        None => {
            let aside = data.join(format!("webhooks-unusable-{now}.key"));
            std::fs::rename(&at, &aside)?;
            eprintln!("Nobody has the key of {}, so it's put aside as {}. Webhooks, and where the log is sent, need new secrets", at.display(), aside.display());
            Ok(())
        }
    }
}

pub(crate) const SEALED: &str = "sealed:";

/// What's in that file, whether it's encrypted or not.
pub(crate) fn opened(b: &[u8], keys: &[DataKey]) -> Option<Zeroizing<Vec<u8>>> {
    match std::str::from_utf8(b).ok().and_then(|s| s.strip_prefix(SEALED)) {
        Some(s) => keys.iter().find_map(|k| k.unseal(HOOKS, s)),
        None => Some(Zeroizing::new(b.to_vec())),
    }
}

pub(crate) fn closed(plain: &[u8], key: Option<&DataKey>) -> Result<Zeroizing<String>> {
    Ok(Zeroizing::new(match key {
        Some(k) => format!("{SEALED}{}", k.seal(HOOKS, plain)),
        None => String::from_utf8(plain.to_vec()).map_err(|_| Error::Broken("the key of webhooks is damaged".into()))?,
    }))
}

/// Writes a database anew, encrypted or not any more, and has it take the place of the one before once it's whole.
fn turned(at: &Path, from: Option<&DataKey>, to: Option<&DataKey>) -> Result<()> {
    let new = at.with_extension("new");
    let _ = std::fs::remove_file(&new);
    {
        let db = crate::store::connect(at, from, false)?;
        // all of it into the one file first
        db.file()?.pragma_update(None, "journal_mode", "DELETE")?;
        let key = to.map_or_else(|| Zeroizing::new("''".into()), DataKey::pragma);
        let name = new.to_str().ok_or_else(|| Error::Bad("The name of the folder can't be used.".into()))?.replace('\'', "''");
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        db.execute_batch(&Zeroizing::new(format!("ATTACH DATABASE '{name}' AS new KEY {}; SELECT sqlcipher_export('new'); PRAGMA new.user_version = {version}; DETACH DATABASE new;", *key)))?;
    }
    crate::backups::whole(&crate::store::connect(&new, to, true)?, &new)?;
    let same = |c: crate::sql::Connection| -> Result<Vec<(String, i64)>> {
        let mut q = c.prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?;
        let names: Vec<String> = q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        names.into_iter().map(|n| Ok((n.clone(), c.query_row(&format!("SELECT count(*) FROM \"{n}\""), [], |r| r.get(0))?))).collect()
    };
    if same(crate::store::connect(at, from, true)?)? != same(crate::store::connect(&new, to, true)?)? {
        return Err(Error::Broken("not everything got into the new database, so the one before stays".into()));
    }
    std::fs::File::open(&new)?.sync_all()?;
    std::fs::rename(&new, at)?;
    for left in ["-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{left}", at.display()));
    }
    Ok(())
}

/// Copies that the server itself made of all its data, such as before an update.
fn copies(data: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = std::fs::read_dir(data).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| {
        let n = p.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        n.ends_with(".db") && (n.starts_with("before-") || n.starts_with("replaced-"))
    }).collect();
    all.sort();
    all
}

/// Encrypts a database that's plain, and the copies that were made of it before updates.
pub fn encrypt(data: &Path, by: &dyn KeyService, now: i64) -> Result<()> {
    let _alone = alone(data)?;
    let at = data.join("server.db");
    match is_plain(&at)? {
        None => return Err(Error::Bad("There's no data yet. It's encrypted from the beginning once the server starts.".into())),
        Some(false) => return Err(Error::Bad("It's encrypted already.".into())),
        Some(true) => {}
    }
    // what was made of one that was cut off is of no use
    let _ = std::fs::remove_file(key_file(&at));
    let k = new_key(&at, by, now)?;
    turned(&at, None, Some(&k))?;
    hooks_file(data, &[], Some(&k), now)?;
    for c in copies(data) {
        if is_plain(&c)? == Some(true) {
            let _ = std::fs::remove_file(key_file(&c));
            let k = new_key(&c, by, now)?;
            turned(&c, None, Some(&k))?;
        }
    }
    Ok(())
}

/// And back, for whoever doesn't want that any more.
pub fn decrypt(data: &Path, by: &dyn KeyService, now: i64) -> Result<()> {
    let _alone = alone(data)?;
    let at = data.join("server.db");
    let k = for_server(data, Some(by), now)?.ok_or_else(|| Error::Bad("It isn't encrypted.".into()))?;
    hooks_file(data, std::slice::from_ref(&k), None, now)?;
    turned(&at, Some(&k), None)?;
    std::fs::remove_file(key_file(&at))?;
    Ok(())
}

/// Gives the database another key, for when somebody may have got hold of the one it has. Backups keep theirs.
pub fn new_data_key(data: &Path, by: &dyn KeyService, now: i64) -> Result<()> {
    let _alone = alone(data)?;
    let at = data.join("server.db");
    // one that was cut off before is brought to an end first
    let old = for_server(data, Some(by), now)?.ok_or_else(|| Error::Bad("It isn't encrypted.".into()))?;
    let new = DataKey::new();
    let wrapped = [by.wrap(&new)?, by.wrap(&old)?];
    // whenever this is cut off, one of the two is the right one
    keep(&at, by, vec![wrapped[1].clone(), wrapped[0].clone()], now)?;
    {
        let db = crate::store::connect(&at, Some(&old), false)?;
        db.file()?.pragma_update(None, "journal_mode", "DELETE")?;
        db.execute_batch(&Zeroizing::new(format!("PRAGMA rekey = {};", *new.pragma())))?;
    }
    crate::backups::whole(&crate::store::connect(&at, Some(&new), true)?, &at)?;
    hooks_file(data, &[old, new.clone()], Some(&new), now)?;
    keep(&at, by, vec![wrapped[0].clone()], now)
}

/// Takes away what's left of something that was cut off, before a server begins. None of it is the only copy of anything.
pub fn tidy(data: &Path) {
    for f in std::fs::read_dir(data).into_iter().flatten().flatten() {
        let n = f.file_name().to_string_lossy().into_owned();
        if n.starts_with("rehearsal-") {
            let _ = std::fs::remove_dir_all(f.path());
        } else if n.ends_with(".half") || n.ends_with(".new") && data.join("server.db").exists() {
            let _ = std::fs::remove_file(f.path());
        }
    }
}

// --------------------------------------------------------------------- while it runs

/// Whether the key could be had lately.
#[derive(Default)]
pub struct Watch(Mutex<Watched>);

#[derive(Default)]
struct Watched {
    /// When it was given last.
    given: i64,
    renewed: i64,
    why: Option<String>,
}

impl Service {
    /// Why nothing can be read just now, if that's so.
    pub fn locked(&self) -> Option<String> {
        self.store.is_locked().then(|| self.watch.0.lock().unwrap_or_else(|e| e.into_inner()).why.clone().unwrap_or_default())
    }

    /// Asks for the key once more. If it isn't given any more, what was read with it is forgotten, and nothing goes on until it is again.
    pub fn look_at_key(&self) -> Result<()> {
        let Some(by) = &self.config.key else { return Ok(()) };
        let now = self.now();
        let got = keys_of(&self.store.path, by.as_ref());
        let mut w = self.watch.0.lock().unwrap_or_else(|e| e.into_inner());
        match got {
            Ok(_) => {
                w.given = now;
                if now - w.renewed > 60 * 60 * 1000 {
                    w.renewed = now;
                    by.renew();
                }
                if self.store.is_locked() {
                    let k = if self.config.database.is_some() { of_postgres(&self.config.data, Some(by.as_ref()), now)? } else { for_server(&self.config.data, Some(by.as_ref()), now)? };
                    self.store.unlock(k)?;
                    w.why = None;
                    drop(w);
                    self.begin()?;
                    println!("The key of the data can be had again, so everything goes on");
                }
            }
            Err(t) => {
                let waits = matches!(t, Trouble::Away(_)) && now - w.given < self.config.key_grace.as_millis() as i64;
                if self.store.is_locked() {
                    w.why = Some(t.why().into());
                } else if waits {
                    eprintln!("the key of the data can't be looked at just now: {}", t.why());
                } else {
                    eprintln!("Everything stops, as the key of the data can't be had: {}", t.why());
                    w.why = Some(t.why().into());
                    self.store.lock()?;
                    self.hub.forget();
                    self.boards.forget();
                }
            }
        }
        Ok(())
    }

    /// Waits until there's something to work with.
    pub async fn usable(&self) {
        while self.store.is_locked() {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    pub(crate) fn has_key_since(&self, now: i64, why: Option<String>) {
        *self.watch.0.lock().unwrap_or_else(|e| e.into_inner()) = Watched { given: now, renewed: 0, why };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_sealed_is_only_opened_as_what_it_is() {
        let (a, b) = (DataKey::new(), DataKey::new());
        let s = a.seal("one", b"words");
        assert_eq!(a.unseal("one", &s).unwrap().as_slice(), b"words");
        assert!(a.unseal("two", &s).is_none() && b.unseal("one", &s).is_none() && a.unseal("one", "").is_none() && a.unseal("one", "AAAA").is_none());
        assert_ne!(s, a.seal("one", b"words"));
        assert_eq!(format!("{a:?}"), "a key");
    }

    #[test]
    fn addresses_of_key_services() {
        let t = |a: &str| Transit::new(a, Token::Given(Zeroizing::new("secret".into())), None);
        assert_eq!(t("https://bao.example.com:8200/transit/diagrams").unwrap().about(), "diagrams at https://bao.example.com:8200/transit");
        assert_eq!(format!("{:?}", t("http://openbao:8200/my/transit/diagrams").unwrap()), "diagrams at http://openbao:8200/my/transit");
        for bad in ["http://bao.example.com:8200/transit/a", "https://bao.example.com/transit", "https://u:p@bao.example.com/transit/a", "ftp://bao/transit/a", "bao/transit/a", "http://10.0.0.1/transit/a"] {
            assert!(t(bad).is_err(), "{bad}");
        }
    }
}

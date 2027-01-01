//! Talks to Postgres. A connection does one thing after the other, as that to a file does. What goes over the wire is done by threads of its own, so
//! whoever asks can be anywhere, also where nothing may be waited for by a runtime.
//!
//! **Only one at a time writes**, as with SQLite: whatever changes something first takes a lock of the database that's let go of at its end. So what's
//! read in a transaction is what's there until it's over. **A lost connection** is made again when something begins. What was in the middle of
//! something fails as a whole, and nothing counts before Postgres has said that it's kept.

use crate::Error;
use bytes::{BufMut, BytesMut};
use futures_util::StreamExt;
use rusqlite::ffi;
use rusqlite::types::Value;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, DigitallySignedStruct, SignatureScheme};
use sha2::{Digest, Sha256};
use std::cell::RefCell;
use std::collections::HashMap;
use std::error::Error as _;
use std::future::Future;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll, Wake, Waker};
use std::time::{Duration, Instant};
use tokio_postgres::config::{Host, SslMode};
use tokio_postgres::error::SqlState;
use tokio_postgres::types::{FromSql, IsNull, ToSql, Type, to_sql_checked};
use tokio_postgres::{Client, NoTls, Statement};
use tokio_postgres_rustls::MakeRustlsConnect;

/// How long somebody else is waited for: one that's just being stopped, or a database that's just starting.
const PATIENCE: Duration = Duration::from_secs(10);
/// So many statements are remembered.
const KNOWN: usize = 2000;

// ------------------------------------------------------------------------ where it is

/// Where the database is and who signs in there. It never shows the password.
#[derive(Clone)]
pub struct Address {
    config: tokio_postgres::Config,
    tls: Option<MakeRustlsConnect>,
    host: String,
    shown: String,
    /// Whether it isn't looked at who answers, although it's on another computer.
    trusting: bool,
}

impl std::fmt::Debug for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.shown)
    }
}

impl std::fmt::Display for Address {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.shown)
    }
}

impl Address {
    /// Reads `postgres://excalipanel:password@db.example.com:5432/excalipanel?sslmode=verify-full`, or a file with that: `file:/run/secrets/database`.
    /// What's wrong with it is told without repeating it.
    pub fn read(text: &str, ca: Option<&Path>) -> Result<Address, String> {
        let kept;
        let text = match text.strip_prefix("file:") {
            Some(p) => {
                kept = std::fs::read_to_string(p).map_err(|e| format!("{p} can't be read: {e}"))?;
                kept.trim()
            }
            None => text.trim(),
        };
        let bad = |why: &str| format!("The address of the database has to be like postgres://user:password@db.example.com:5432/excalipanel, or file: and a file with that. {why}");
        if !text.starts_with("postgres://") && !text.starts_with("postgresql://") {
            return Err(bad("This begins with something else."));
        }
        let (at, asked) = text.split_once('?').unwrap_or((text, ""));
        let mut mode = "prefer";
        let mut rest = vec![];
        for p in asked.split('&').filter(|p| !p.is_empty()) {
            match p.split_once('=') {
                Some(("sslmode", m)) => mode = m,
                Some(("sslrootcert", _)) => return Err("Whom to trust besides everybody else is in EXCALIPANEL_CA, and not in sslrootcert.".into()),
                _ => rest.push(p),
            }
        }
        let mut config: tokio_postgres::Config = [at, &rest.join("&")].join(if rest.is_empty() { "" } else { "?" }).parse().map_err(|e: tokio_postgres::Error| bad(&format!("It can't be read: {}.", e.source().map(ToString::to_string).unwrap_or_default())))?;
        let (ssl, trust) = match mode {
            "disable" => (SslMode::Disable, None),
            "prefer" => (SslMode::Prefer, Some(Trust::Anybody)),
            "require" => (SslMode::Require, Some(Trust::Anybody)),
            "verify-ca" => (SslMode::Require, Some(Trust::Known)),
            "verify-full" => (SslMode::Require, Some(Trust::Named)),
            _ => return Err("sslmode is one of disable, prefer, require, verify-ca and verify-full.".into()),
        };
        config.ssl_mode(ssl).connect_timeout(Duration::from_secs(5)).tcp_user_timeout(Duration::from_secs(30));
        config.keepalives_idle(Duration::from_secs(30)).keepalives_interval(Duration::from_secs(10)).keepalives_retries(3);
        if config.get_application_name().is_none() {
            config.application_name("excalipanel");
        }
        let host = match config.get_hosts().first() {
            // what's before the last @ is the password, and with one that wasn't written as %40 that isn't clear any more
            Some(Host::Tcp(h)) if h.contains('@') => return Err(bad("There's an @ too many. One in the password is written as %40.")),
            Some(Host::Tcp(h)) => format!("{h}:{}", config.get_ports().first().unwrap_or(&5432)),
            #[cfg(unix)]
            Some(Host::Unix(p)) => p.display().to_string(),
            _ => return Err(bad("It doesn't say on which computer.")),
        };
        let shown = format!("Postgres at {host}/{}", config.get_dbname().or(config.get_user()).unwrap_or_default());
        // a name without a dot is of a container right next to this one
        let near = match config.get_hosts().first() {
            Some(Host::Tcp(h)) => h.trim_matches(['[', ']']).parse::<std::net::IpAddr>().map_or(!h.contains('.'), |a| a.is_loopback()),
            _ => true,
        };
        Ok(Address { config, tls: trust.map(|t| t.tls(ca)).transpose()?, host, shown, trusting: !near && !mode.starts_with("verify") })
    }

    pub fn is_trusting(&self) -> bool {
        self.trusting
    }

    /// The computer that has it.
    pub fn host(&self) -> &str {
        &self.host
    }
}

/// Whom it's encrypted for, as `sslmode` has it everywhere else.
enum Trust {
    /// Nobody can listen in, but it could be somebody else.
    Anybody,
    /// A certificate by somebody who's trusted.
    Known,
    /// One for that name.
    Named,
}

impl Trust {
    fn tls(self, ca: Option<&Path>) -> Result<MakeRustlsConnect, String> {
        let by = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let known = match self {
            Trust::Anybody => None,
            _ => {
                let mut roots = rustls::RootCertStore::empty();
                roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
                for c in ca.map(crate::crypt::authorities).transpose()?.unwrap_or_default() {
                    roots.add(c.into()).map_err(|e| format!("EXCALIPANEL_CA has a certificate that can't be used: {e}"))?;
                }
                let v = rustls::client::WebPkiServerVerifier::builder_with_provider(Arc::new(roots), by.clone()).build();
                Some(v.map_err(|e| format!("There's nobody to trust for the certificate of the database: {e}"))?)
            }
        };
        let looks = Arc::new(Looks { known, named: matches!(self, Trust::Named), by: by.clone() });
        let c = rustls::ClientConfig::builder_with_provider(by).with_safe_default_protocol_versions().map_err(|e| e.to_string())?;
        Ok(MakeRustlsConnect::new(c.dangerous().with_custom_certificate_verifier(looks).with_no_client_auth()))
    }
}

#[derive(Debug)]
struct Looks {
    known: Option<Arc<rustls::client::WebPkiServerVerifier>>,
    named: bool,
    by: Arc<rustls::crypto::CryptoProvider>,
}

impl ServerCertVerifier for Looks {
    fn verify_server_cert(&self, end: &CertificateDer, between: &[CertificateDer], name: &ServerName, ocsp: &[u8], now: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        let Some(k) = &self.known else { return Ok(ServerCertVerified::assertion()) };
        match k.verify_server_cert(end, between, name, ocsp, now) {
            // that's looked at last, so the rest is fine
            Err(rustls::Error::InvalidCertificate(CertificateError::NotValidForName | CertificateError::NotValidForNameContext { .. })) if !self.named => Ok(ServerCertVerified::assertion()),
            r => r,
        }
    }

    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(m, c, d, &self.by.signature_verification_algorithms)
    }

    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(m, c, d, &self.by.signature_verification_algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.by.signature_verification_algorithms.supported_schemes()
    }
}

// ------------------------------------------------------------------------ the wire

/// What has the connections. It's there until the program ends.
fn wires() -> &'static tokio::runtime::Runtime {
    static R: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    R.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).thread_name("postgres").enable_all().build().expect("there can be two more threads"))
}

/// Waits here, whatever this thread is of. What's waited for goes on elsewhere.
fn wait<T>(f: impl Future<Output = T>) -> T {
    struct Up(std::thread::Thread);
    impl Wake for Up {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let up = Waker::from(Arc::new(Up(std::thread::current())));
    let mut f = std::pin::pin!(f);
    loop {
        match f.as_mut().poll(&mut Context::from_waker(&up)) {
            Poll::Ready(t) => return t,
            Poll::Pending => std::thread::park(),
        }
    }
}

type Wrong = tokio_postgres::Error;

fn connected(a: &Address) -> Result<Client, Wrong> {
    let (config, tls) = (a.config.clone(), a.tls.clone());
    let (say, hear) = std::sync::mpsc::channel();
    wires().spawn(async move {
        match tls {
            Some(t) => match config.connect(t).await {
                Ok((c, wire)) => {
                    let _ = say.send(Ok(c));
                    let _ = wire.await;
                }
                Err(e) => drop(say.send(Err(e))),
            },
            None => match config.connect(NoTls).await {
                Ok((c, wire)) => {
                    let _ = say.send(Ok(c));
                    let _ = wire.await;
                }
                Err(e) => drop(say.send(Err(e))),
            },
        }
    });
    hear.recv().expect("it always says something")
}

/// What it says itself. What's in a row isn't in that, unlike in its details.
fn words(e: &Wrong) -> String {
    match (e.as_db_error(), e.source()) {
        (Some(d), _) => d.message().into(),
        (None, Some(s)) => format!("{e}: {s}"),
        (None, None) => e.to_string(),
    }
}

/// Whether the connection is gone, and not only what was asked for wrong.
fn lost(e: &Wrong) -> bool {
    let gone = [SqlState::ADMIN_SHUTDOWN, SqlState::CRASH_SHUTDOWN, SqlState::CANNOT_CONNECT_NOW];
    e.is_closed() || e.code().is_some_and(|c| gone.contains(c)) || e.source().is_some_and(|s| s.is::<std::io::Error>())
}

/// As SQLite would say it, so that it's understood wherever that is.
fn as_sqlite(e: &Wrong) -> rusqlite::Error {
    let code = match e.code() {
        _ if lost(e) => return gone(),
        Some(c) if *c == SqlState::UNIQUE_VIOLATION => ffi::SQLITE_CONSTRAINT_UNIQUE,
        Some(c) if *c == SqlState::FOREIGN_KEY_VIOLATION => ffi::SQLITE_CONSTRAINT_FOREIGNKEY,
        Some(c) if *c == SqlState::NOT_NULL_VIOLATION => ffi::SQLITE_CONSTRAINT_NOTNULL,
        Some(c) if *c == SqlState::CHECK_VIOLATION => ffi::SQLITE_CONSTRAINT_CHECK,
        Some(c) if c.code().starts_with("23") => ffi::SQLITE_CONSTRAINT_TRIGGER,
        Some(c) if *c == SqlState::LOCK_NOT_AVAILABLE => ffi::SQLITE_BUSY,
        _ => ffi::SQLITE_ERROR,
    };
    failure(code, &words(e))
}

const OURS: &str = "Postgres: ";

fn failure(code: i32, words: &str) -> rusqlite::Error {
    rusqlite::Error::SqliteFailure(ffi::Error::new(code), Some(format!("{OURS}{words}")))
}

fn gone() -> rusqlite::Error {
    failure(ffi::SQLITE_IOERR, "the connection was lost")
}

// ------------------------------------------------------------------------- one connection

/// What a connection is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// The one server that there can be.
    Server,
    /// A command next to it, or a backup.
    Beside,
    /// Something that changes all of it, so nobody else may be there.
    Alone,
}

pub struct Postgres {
    address: Address,
    how: How,
    inner: RefCell<Inner>,
}

#[derive(Clone, Copy, PartialEq)]
enum Inside {
    Nothing,
    /// Between its beginning and its end.
    Something,
    /// Something in it went wrong, so nothing of it can be kept any more.
    Broken,
}

struct Inner {
    client: Client,
    known: HashMap<(String, Vec<Type>), Statement>,
    /// Which statements change something.
    changes: HashMap<String, bool>,
    inside: Inside,
    /// What the lock for writing is called.
    writing: i64,
    /// What this server wrote down when it began. If it's something else later, another one was there in between.
    mark: Option<String>,
    /// When it couldn't be reached last.
    away: Option<Instant>,
}

impl Postgres {
    pub(super) fn open(address: &Address, how: How) -> crate::Result<Postgres> {
        let (client, writing) = begun(address, how, PATIENCE)?;
        let inner = Inner { client, known: HashMap::new(), changes: HashMap::new(), inside: Inside::Nothing, writing, mark: None, away: None };
        Ok(Postgres { address: address.clone(), how, inner: RefCell::new(inner) })
    }

    /// Makes the connection again if it's gone. The locks went with it, so whoever took them meanwhile keeps them.
    fn again(&self, i: &mut Inner) -> crate::Result<()> {
        if self.how == How::Alone {
            return Err(Error::Broken(format!("the connection to {} was lost", self.address)));
        }
        // those who waited for the first who tried don't wait for as long each
        let patience = if i.away.is_some_and(|t| t.elapsed() < Duration::from_secs(5)) { Duration::ZERO } else { PATIENCE / 2 };
        let made = begun(&self.address, self.how, patience);
        i.away = made.is_err().then(Instant::now);
        let (client, writing) = made?;
        if let Some(m) = &i.mark {
            let now = wait(client.query_opt("SELECT mark FROM excalipanel", &[])).map_err(|e| self.wrong(&e))?.and_then(|r| r.get::<_, Option<String>>(0));
            if now.as_ref() != Some(m) {
                return Err(Error::Broken(format!("another server has used {} meanwhile, so what this one knows isn't right any more. Start it again", self.address)));
            }
        }
        (i.client, i.writing) = (client, writing);
        i.known.clear();
        eprintln!("the connection to {} is there again", self.address);
        Ok(())
    }

    fn wrong(&self, e: &Wrong) -> Error {
        Error::Broken(format!("{}: {}", self.address, words(e)))
    }

    /// Remembers that this server has it now.
    pub(crate) fn has_it(&self) -> crate::Result<()> {
        let m = crate::new_id();
        self.execute("UPDATE excalipanel SET mark = ?", &[Value::Text(m.to_string())])?;
        self.inner.borrow_mut().mark = Some(m.to_string());
        Ok(())
    }

    /// Begins something with these words. Nothing was done yet, so it can be tried once more with another connection.
    fn begins(&self, words: impl Fn(&Inner) -> String) -> rusqlite::Result<()> {
        let mut i = self.inner.borrow_mut();
        if i.inside != Inside::Nothing {
            return Err(failure(ffi::SQLITE_ERROR, "something else isn't over yet"));
        }
        let mut done = if i.client.is_closed() { None } else { Some(wait(i.client.batch_execute(&words(&i)))) };
        if done.as_ref().is_none_or(|d| d.as_ref().is_err_and(lost)) {
            self.again(&mut i).map_err(|e| failure(ffi::SQLITE_IOERR, &e.to_string()))?;
            done = Some(wait(i.client.batch_execute(&words(&i))));
        }
        match done {
            Some(Err(e)) => {
                // it may have begun, and only the lock wasn't to be had
                let _ = wait(i.client.batch_execute("ROLLBACK"));
                Err(as_sqlite(&e))
            }
            _ => {
                i.inside = Inside::Something;
                Ok(())
            }
        }
    }

    pub(super) fn begin(&self) -> rusqlite::Result<()> {
        self.begins(|i| format!("BEGIN ISOLATION LEVEL READ COMMITTED READ WRITE; SELECT pg_advisory_xact_lock({})", i.writing))
    }

    /// Everything that's read until it's over is as it is now, while others go on.
    pub(crate) fn begin_reading(&self) -> rusqlite::Result<()> {
        self.begins(|_| "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY".into())
    }

    pub(super) fn commit(&self) -> rusqlite::Result<()> {
        let was = self.inner.borrow().inside;
        if was != Inside::Something {
            self.roll_back();
            // Postgres would say nothing, and keep nothing
            return Err(if self.inner.borrow().client.is_closed() { gone() } else { failure(ffi::SQLITE_ABORT, "a part of it went wrong, so nothing of it is kept") });
        }
        let mut i = self.inner.borrow_mut();
        i.inside = Inside::Nothing;
        wait(i.client.batch_execute("COMMIT")).map_err(|e| as_sqlite(&e))
    }

    pub(super) fn roll_back(&self) {
        let mut i = self.inner.borrow_mut();
        i.inside = Inside::Nothing;
        if !i.client.is_closed() {
            let _ = wait(i.client.batch_execute("ROLLBACK"));
        }
    }

    /// Does something by itself, which is written as anything else is.
    fn alone<T>(&self, f: impl FnOnce() -> rusqlite::Result<T>) -> rusqlite::Result<T> {
        self.begin()?;
        match f() {
            Ok(t) => self.commit().map(|()| t),
            Err(e) => {
                self.roll_back();
                Err(e)
            }
        }
    }

    pub(super) fn execute(&self, sql: &str, v: &[Value]) -> rusqlite::Result<usize> {
        if self.inner.borrow().inside == Inside::Nothing {
            return self.alone(|| self.execute(sql, v));
        }
        self.within(sql, v, |c, s, v| wait(c.execute(s, v))).map(|n| n as usize)
    }

    pub(super) fn query(&self, sql: &str, v: &[Value]) -> rusqlite::Result<Vec<Vec<Value>>> {
        if self.inner.borrow().inside == Inside::Nothing {
            if self.inner.borrow_mut().changes(sql) {
                return self.alone(|| self.query(sql, v));
            }
            // one that only reads can be asked again
            let dead = self.inner.borrow().client.is_closed();
            let first = if dead { Err(gone()) } else { self.read(sql, v) };
            if first.is_ok() || !self.inner.borrow().client.is_closed() && !first.as_ref().is_err_and(is_away) {
                return first;
            }
            self.again(&mut self.inner.borrow_mut()).map_err(|e| failure(ffi::SQLITE_IOERR, &e.to_string()))?;
        }
        self.read(sql, v)
    }

    fn read(&self, sql: &str, v: &[Value]) -> rusqlite::Result<Vec<Vec<Value>>> {
        self.within(sql, v, |c, s, v| wait(c.query(s, v)))?.iter().map(read).collect()
    }

    fn within<T>(&self, sql: &str, v: &[Value], f: impl FnOnce(&Client, &Statement, &[&(dyn ToSql + Sync)]) -> Result<T, Wrong>) -> rusqlite::Result<T> {
        let mut i = self.inner.borrow_mut();
        if i.inside == Inside::Broken {
            return Err(failure(ffi::SQLITE_ABORT, "a part of it went wrong before"));
        }
        let args: Vec<Arg> = v.iter().map(Arg).collect();
        let args: Vec<&(dyn ToSql + Sync)> = args.iter().map(|a| a as &(dyn ToSql + Sync)).collect();
        let done = i.statement(sql, v).and_then(|s| f(&i.client, &s, &args).map_err(|e| as_sqlite(&e)));
        if done.is_err() && i.inside == Inside::Something {
            i.inside = Inside::Broken;
        }
        done
    }

    /// A step of the tables, or several.
    pub(super) fn batch(&self, sql: &str) -> rusqlite::Result<()> {
        super::schema(sql).map_err(|e| failure(ffi::SQLITE_ERROR, &e))?.iter().try_for_each(|s| self.raw(s))
    }

    /// Something that's said as Postgres wants it.
    pub(crate) fn raw(&self, sql: &str) -> rusqlite::Result<()> {
        let mut i = self.inner.borrow_mut();
        // what's known of tables may not be so any more
        i.known.clear();
        wait(i.client.batch_execute(sql)).map_err(|e| {
            if i.inside == Inside::Something {
                i.inside = Inside::Broken;
            }
            as_sqlite(&e)
        })
    }

    /// Goes through rows that are too many to have at once.
    pub(crate) fn each(&self, sql: &str, mut f: impl FnMut(&[Value]) -> crate::Result<()>) -> crate::Result<()> {
        let mut rows = Box::pin(self.within(sql, &[], |c, s, _| wait(c.query_raw(s, std::iter::empty::<&(dyn ToSql + Sync)>())))?);
        while let Some(r) = wait(rows.next()) {
            f(&read(&r.map_err(|e| as_sqlite(&e))?)?)?;
        }
        Ok(())
    }

    /// Puts many rows into a table.
    pub(crate) fn fill(&self, table: &str, columns: &[(String, String)], next: &mut dyn FnMut() -> crate::Result<Option<Vec<Value>>>) -> crate::Result<u64> {
        let types: Vec<Type> = columns.iter().map(|c| match c.1.as_str() {
            "INTEGER" => Type::INT8,
            "BLOB" => Type::BYTEA,
            "REAL" => Type::FLOAT8,
            _ => Type::TEXT,
        }).collect();
        let names: Vec<String> = columns.iter().map(|c| format!("\"{}\"", c.0)).collect();
        let i = self.inner.borrow();
        let sink = wait(i.client.copy_in(&format!("COPY \"{table}\" ({}) FROM STDIN BINARY", names.join(", ")))).map_err(|e| self.wrong(&e))?;
        let mut w = Box::pin(tokio_postgres::binary_copy::BinaryCopyInWriter::new(sink, &types));
        while let Some(r) = next()? {
            wait(w.as_mut().write_raw(r.iter().map(Arg))).map_err(|e| self.wrong(&e))?;
        }
        wait(w.as_mut().finish()).map_err(|e| self.wrong(&e))
    }
}

/// Whether something only went wrong as the connection was lost.
pub fn is_away(e: &rusqlite::Error) -> bool {
    matches!(e, rusqlite::Error::SqliteFailure(f, Some(m)) if f.extended_code.get() == ffi::SQLITE_IOERR && m.starts_with(OURS))
}

impl Inner {
    fn changes(&mut self, sql: &str) -> bool {
        if let Some(c) = self.changes.get(sql) {
            return *c;
        }
        let c = super::words::query(sql, &[]).is_ok_and(|q| q.1);
        if self.changes.len() >= KNOWN {
            self.changes.clear();
        }
        self.changes.insert(sql.into(), c);
        c
    }

    /// Has it be understood once. What's put in is said to be what it is, as SQLite sees it, and isn't guessed from where it stands.
    fn statement(&mut self, sql: &str, v: &[Value]) -> rusqlite::Result<Statement> {
        let types: Vec<Type> = v.iter().map(|v| match v {
            Value::Null => Type::UNKNOWN,
            Value::Integer(_) => Type::INT8,
            Value::Real(_) => Type::FLOAT8,
            Value::Text(_) => Type::TEXT,
            Value::Blob(_) => Type::BYTEA,
        }).collect();
        let at = (sql.to_string(), types);
        if let Some(s) = self.known.get(&at) {
            return Ok(s.clone());
        }
        let missing: Vec<bool> = v.iter().map(|v| *v == Value::Null).collect();
        let (said, _) = super::words::query(sql, &missing).map_err(|e| failure(ffi::SQLITE_ERROR, &format!("{e}: {sql}")))?;
        let types: Vec<Type> = at.1.iter().map(|t| if *t == Type::UNKNOWN { Type::TEXT } else { t.clone() }).collect();
        let s = wait(self.client.prepare_typed(&said, &types)).map_err(|e| match as_sqlite(&e) {
            rusqlite::Error::SqliteFailure(f, Some(m)) if !lost(&e) => rusqlite::Error::SqliteFailure(f, Some(format!("{m}, in {said}"))),
            e => e,
        })?;
        if self.known.len() >= KNOWN {
            self.known.clear();
        }
        self.known.insert(at, s.clone());
        Ok(s)
    }
}

/// Connects, and takes the locks for what it's for.
fn begun(a: &Address, how: How, patience: Duration) -> crate::Result<(Client, i64)> {
    let until = Instant::now() + patience;
    let wrong = |e: Wrong| Error::Broken(format!("{a}: {}", words(&e)));
    let client = loop {
        match connected(a) {
            Ok(c) => break c,
            // it may only just be starting
            Err(e) if lost(&e) && !words(&e).contains("certificate") && Instant::now() < until => std::thread::sleep(Duration::from_millis(200)),
            Err(e) => return Err(Error::Broken(format!("{a} can't be used: {}", words(&e)))),
        }
    };
    let r = wait(client.query_one("SELECT current_schema()::text, current_setting('server_encoding'), current_setting('server_version_num')::int, current_setting('synchronous_commit')", &[])).map_err(wrong)?;
    let schema: Option<String> = r.get(0);
    let schema = schema.ok_or_else(|| Error::Broken(format!("{a} has no schema to put tables into. See search_path")))?;
    if r.get::<_, &str>(1) != "UTF8" {
        return Err(Error::Broken(format!("{a} doesn't keep texts as UTF8, which it has to. That's said when a database is made")));
    }
    if r.get::<_, i32>(2) < 130_000 {
        return Err(Error::Broken(format!("{a} is older than version 13")));
    }
    // what's said to be kept is on a disk
    let sync = if r.get::<_, &str>(3) == "off" { "SET synchronous_commit = on; " } else { "" };
    wait(client.batch_execute(&format!("{sync}SET standard_conforming_strings = on; SET client_min_messages = warning; SET lock_timeout = '10s'; SET statement_timeout = 0; SET idle_in_transaction_session_timeout = 0; SET jit = off; \
        SET tcp_keepalives_idle = 30; SET tcp_keepalives_interval = 10; SET tcp_keepalives_count = 3"))).map_err(wrong)?;
    // each schema of a database can be that of another server
    let lock = |what: &str| i64::from_be_bytes(Sha256::digest(format!("excalipanel {what} {schema}"))[..8].try_into().expect("they're 8"));
    let (server, used) = (lock("server"), lock("used"));
    let takes = match how {
        How::Server => format!("SELECT pg_try_advisory_lock_shared({used}) AND pg_try_advisory_lock({server})"),
        How::Beside => format!("SELECT pg_try_advisory_lock_shared({used})"),
        How::Alone => format!("SELECT pg_try_advisory_lock({used})"),
    };
    while !wait(client.query_one(&takes, &[])).map_err(wrong)?.get::<_, bool>(0) {
        if Instant::now() >= until {
            return Err(Error::Conflict(match how {
                How::Server => format!("Another server uses {a}, or it's being changed as a whole just now. Only one can use it at a time."),
                How::Beside => format!("{a} is being changed as a whole just now."),
                How::Alone => format!("A server uses {a}. Stop it first."),
            }));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok((client, lock("writing")))
}

// ------------------------------------------------------------------------ values

fn read(r: &tokio_postgres::Row) -> rusqlite::Result<Vec<Value>> {
    (0..r.len()).map(|i| r.try_get::<_, Got>(i).map(|g| g.0).map_err(|e| failure(ffi::SQLITE_MISMATCH, &words(&e)))).collect()
}

/// Postgres can't keep a zero in a text, and SQLite can. So that one is written as two others, and still comes before all of them.
fn kept(s: &str) -> std::borrow::Cow<'_, str> {
    if s.contains(['\0', '\u{1}']) { s.replace('\u{1}', "\u{1}\u{2}").replace('\0', "\u{1}\u{1}").into() } else { s.into() }
}

fn unkept(s: &str) -> String {
    if s.contains('\u{1}') { s.replace("\u{1}\u{1}", "\0").replace("\u{1}\u{2}", "\u{1}") } else { s.into() }
}

struct Got(Value);

type Odd = Box<dyn std::error::Error + Sync + Send>;

impl<'a> FromSql<'a> for Got {
    fn from_sql(t: &Type, b: &'a [u8]) -> Result<Got, Odd> {
        Ok(Got(match *t {
            Type::INT8 => Value::Integer(i64::from_be_bytes(b.try_into()?)),
            Type::INT4 => Value::Integer(i32::from_be_bytes(b.try_into()?).into()),
            Type::BOOL => Value::Integer((b == [1]).into()),
            Type::FLOAT8 => Value::Real(f64::from_be_bytes(b.try_into()?)),
            Type::NUMERIC => Value::Integer(whole(b).ok_or("this number isn't one that SQLite would give")?),
            Type::BYTEA => Value::Blob(b.to_vec()),
            Type::TEXT | Type::VARCHAR | Type::NAME | Type::UNKNOWN => Value::Text(unkept(std::str::from_utf8(b)?)),
            _ => return Err(format!("nothing here is a {t}").into()),
        }))
    }

    fn from_sql_null(_: &Type) -> Result<Got, Odd> {
        Ok(Got(Value::Null))
    }

    fn accepts(_: &Type) -> bool {
        true
    }
}

/// A sum of large numbers comes as one that can have any size. It has groups of four digits, and how many are before the point.
fn whole(b: &[u8]) -> Option<i64> {
    let n = |i: usize| Some(i16::from_be_bytes(b.get(2 * i..2 * i + 2)?.try_into().ok()?));
    let (groups, weight, sign) = (n(0)?, n(1)?, n(2)?);
    if !matches!(sign, 0 | 0x4000) || groups > weight + 1 && groups > 0 || weight > 4 {
        return None;
    }
    let mut out: i128 = 0;
    for g in 0..=weight {
        out = out * 10_000 + i128::from(if g < groups { n(4 + g as usize)? } else { 0 });
    }
    i64::try_from(if sign == 0 { out } else { -out }).ok()
}

#[derive(Debug)]
struct Arg<'a>(&'a Value);

impl ToSql for Arg<'_> {
    fn to_sql(&self, t: &Type, out: &mut BytesMut) -> Result<IsNull, Odd> {
        match (self.0, t) {
            (Value::Null, _) => return Ok(IsNull::Yes),
            (Value::Integer(n), &Type::INT8) => out.put_i64(*n),
            (Value::Real(n), &Type::FLOAT8) => out.put_f64(*n),
            (Value::Text(s), &Type::TEXT) => out.put_slice(kept(s).as_bytes()),
            (Value::Blob(b), &Type::BYTEA) => out.put_slice(b),
            (v, t) => return Err(format!("a {} isn't a {t}", v.data_type()).into()),
        }
        Ok(IsNull::No)
    }

    fn accepts(_: &Type) -> bool {
        true
    }

    to_sql_checked!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_never_tells_the_password() {
        let a = Address::read("postgres://ann:s3cret@db.example.com:5433/diagrams?sslmode=verify-ca&application_name=x", None);
        // there may be nobody to trust on this computer
        if let Ok(a) = a {
            assert_eq!(format!("{a} {a:?}"), "Postgres at db.example.com:5433/diagrams Postgres at db.example.com:5433/diagrams");
        }
        assert_eq!(Address::read("postgres://ann@db", None).unwrap().to_string(), "Postgres at db:5432/ann");
        let trusting = |a: &str| Address::read(a, None).unwrap().is_trusting();
        assert!(trusting("postgres://ann@db.example.com") && trusting("postgres://ann@10.0.0.1/x?sslmode=require") && !trusting("postgres://ann@127.0.0.1") && !trusting("postgres://ann@db"));
        for bad in ["mysql://ann:s3cret@db/x", "postgres://ann:s3cret@db:port/x", "postgres://ann:s3cret@db/x?sslmode=maybe", "postgres://ann:s3cret@db/x?sslrootcert=/x", "postgres://ann:s3cret@db/x?what=1", "postgres:///s3cret", "file:/nowhere/s3"] {
            let e = Address::read(bad, None).unwrap_err();
            assert!(!e.contains("s3cret"), "{e}");
        }
    }

    #[test]
    fn a_zero_in_a_text_comes_back() {
        for s in ["", "a", "\0", "\u{1}", "\0\u{1}\0\0", "a\u{1}\u{1}\u{2}b\0", "\u{2}"] {
            assert_eq!(unkept(&kept(s)), s);
            assert!(!kept(s).contains('\0'));
        }
        let mut all = ["a\0b", "a", "a\u{1}", "a\u{2}", "a\0", "\0", "", "a\u{1}\0"];
        all.sort();
        assert!(all.is_sorted_by_key(|s| kept(s).into_owned()));
    }

    #[test]
    fn sums() {
        let n = |g: &[i16], w: i16, sign: i16| [&[g.len() as i16, w, sign, 0], g].concat().iter().flat_map(|n| n.to_be_bytes()).collect::<Vec<u8>>();
        assert_eq!(whole(&n(&[], 0, 0)), Some(0));
        assert_eq!(whole(&n(&[12, 3456], 1, 0)), Some(123_456));
        assert_eq!(whole(&n(&[5], 2, 0x4000)), Some(-500_000_000));
        assert_eq!(whole(&n(&[1, 5000], 0, 0)), None, "that's 1.5");
        assert_eq!(whole(&n(&[922, 3372, 368, 5477, 5807], 4, 0)), Some(i64::MAX));
        assert_eq!(whole(&n(&[922, 3372, 368, 5477, 5808], 4, 0)), None);
    }
}

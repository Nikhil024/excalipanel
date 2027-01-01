//! Mail. It's put into the database along with what it's about, and sent after that, so a mail server that's away holds up nobody.
//! Each is plain text: nothing in it tells whether it was read, and nothing of a landscape is in it.

use crate::error::{Error, Result};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use lettre::message::{Mailbox as Address, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::transport::smtp::client::{Tls, TlsParameters};
use lettre::{Message, SmtpTransport, Transport};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const MINUTE: i64 = 60 * 1000;
/// How long it waits after each time that it didn't work. After the last one it's given up.
const AGAIN: [i64; 7] = [MINUTE, 5 * MINUTE, 15 * MINUTE, 60 * MINUTE, 3 * 60 * MINUTE, 8 * 60 * MINUTE, 16 * 60 * MINUTE];
/// Whoever took one and says nothing for this long isn't there any more.
const SENDING: i64 = 10 * MINUTE;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mail {
    pub to: String,
    pub subject: String,
    pub text: String,
}

/// Why one wasn't sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotSent {
    pub why: String,
    /// Whether there's no use in trying again, such as with an address that nobody has.
    pub for_good: bool,
}

/// What takes mail away from here.
pub trait Post: Send + Sync + std::fmt::Debug {
    /// `id` stays the same if one has to be sent again, so that whoever gets it twice can tell.
    fn send(&self, id: &str, m: &Mail) -> std::result::Result<(), NotSent>;
}

/// A mail server.
pub struct Smtp {
    from: Address,
    host: String,
    server: SmtpTransport,
}

impl std::fmt::Debug for Smtp {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} at {}", self.from, self.host)
    }
}

impl Smtp {
    /// `at` is a name, with a port after a colon if it isn't 587. What's sent is always encrypted, but on this computer.
    pub fn new(at: &str, signs_in: Option<(String, String)>, from: &str) -> std::result::Result<Smtp, String> {
        let (host, port) = match at.rsplit_once(':') {
            Some((h, p)) => (h, p.parse::<u16>().map_err(|_| format!("EXCALIPANEL_SMTP has to be like mail.example.com:587, and {at} isn't"))?),
            None => (at, 587),
        };
        let from: Address = from.parse().map_err(|e| format!("EXCALIPANEL_MAIL_FROM has to be a mail address: {e}"))?;
        let tls = if matches!(host, "localhost" | "127.0.0.1") {
            Tls::None
        } else {
            let p = TlsParameters::new(host.into()).map_err(|e| format!("EXCALIPANEL_SMTP: {e}"))?;
            if port == 465 { Tls::Wrapper(p) } else { Tls::Required(p) }
        };
        let mut b = SmtpTransport::builder_dangerous(host).port(port).tls(tls).timeout(Some(Duration::from_secs(30)));
        if let Some((user, password)) = signs_in {
            b = b.credentials(Credentials::new(user, password));
        }
        Ok(Smtp { from, host: host.into(), server: b.build() })
    }
}

impl Post for Smtp {
    fn send(&self, id: &str, m: &Mail) -> std::result::Result<(), NotSent> {
        let bad = |why: String| NotSent { why, for_good: true };
        let to: Address = m.to.parse().map_err(|_| bad("its address can't be read".into()))?;
        let domain = self.from.email.domain();
        let made = Message::builder().from(self.from.clone()).to(to).subject(&m.subject).message_id(Some(format!("<{id}@{domain}>")));
        let made = made.header(ContentType::TEXT_PLAIN).body(m.text.clone()).map_err(|e| bad(e.to_string()))?;
        self.server.send(&made).map(drop).map_err(|e| NotSent { for_good: e.is_permanent(), why: e.to_string() })
    }
}

/// Keeps what would have been sent, for tests and for trying things out.
#[derive(Debug, Default)]
pub struct Mailbox {
    pub all: Mutex<Vec<Mail>>,
    /// Said to whoever sends, as long as there's something in here. The last one comes first.
    pub refuses: Mutex<Vec<NotSent>>,
}

impl Mailbox {
    /// What came since the last time it was looked at.
    pub fn take(&self) -> Vec<Mail> {
        std::mem::take(&mut self.all.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

impl Post for Mailbox {
    fn send(&self, _: &str, m: &Mail) -> std::result::Result<(), NotSent> {
        if let Some(no) = self.refuses.lock().unwrap_or_else(|e| e.into_inner()).pop() {
            return Err(no);
        }
        self.all.lock().unwrap_or_else(|e| e.into_inner()).push(m.clone());
        Ok(())
    }
}

/// An address as it's kept, if it can be one.
pub fn address(s: &str) -> Option<String> {
    let s = s.trim().to_lowercase();
    let fits = s.len() <= 254 && s.is_ascii() && !s.contains(['"', '<', '>', ' ']) && s.parse::<lettre::Address>().is_ok();
    (fits && domain_of(&s).contains('.')).then_some(s)
}

/// What's behind the last @.
pub fn domain_of(email: &str) -> &str {
    email.rsplit_once('@').map_or("", |e| e.1)
}

/// A name that somebody chose, for the text of a mail. Nobody can have the server send links of theirs by calling themselves one.
pub fn name(s: &str) -> String {
    said(s, 60)
}

/// A version, in which what's behind a dot is mostly a number, and that leads nowhere.
pub fn version(s: &str) -> String {
    let s: Vec<char> = s.chars().filter(|c| is_seen(*c)).take(60).collect();
    let letter = |i: usize| s.get(i + 1).is_some_and(|c| c.is_alphabetic());
    s.iter().enumerate().map(|(i, c)| match c {
        '.' | ':' if letter(i) => '·',
        '/' | '\\' | '@' => ' ',
        c => *c,
    }).collect()
}

/// Whether a letter is one that's seen, and doesn't have others be read in another order.
fn is_seen(c: char) -> bool {
    !c.is_control() && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// The same as `name` for something longer.
pub fn said(s: &str, most: usize) -> String {
    let s: Vec<char> = s.chars().filter(|c| is_seen(*c)).take(most).collect();
    let next = |i: usize| s.get(i + 1).is_some_and(|c| c.is_alphanumeric());
    s.iter().enumerate().map(|(i, c)| match c {
        '.' | ':' if next(i) => '·',
        '/' | '\\' | '@' => ' ',
        c => *c,
    }).collect()
}

/// Puts one into the queue, as a part of what it's about. With the same key it's sent once, however often this is done.
pub fn put(t: &Connection, key: &str, m: &Mail, now: i64) -> Result<()> {
    t.execute(
        "INSERT OR IGNORE INTO mail (id, key, receiver, subject, text, created, due) VALUES (?, ?, ?, ?, ?, ?, ?)",
        params![new_id(), key, m.to, m.subject, m.text, now, now],
    )?;
    Ok(())
}

/// Takes back what wasn't sent yet. `keys` is how these begin.
pub fn take_back(t: &Connection, keys: &str) -> Result<()> {
    t.execute("DELETE FROM mail WHERE sent IS NULL AND substr(key, 1, length(?1)) = ?1", [keys])?;
    Ok(())
}

/// What became of one: `waiting`, `sent` or `failed`. Nothing if there was none.
pub fn state(db: &Connection, key: &str) -> Result<Option<&'static str>> {
    let found = db.query_row("SELECT sent IS NOT NULL, failed IS NOT NULL FROM mail WHERE key = ?", [key], |r| Ok((r.get::<_, bool>(0)?, r.get::<_, bool>(1)?))).optional()?;
    Ok(found.map(|f| match f {
        (true, _) => "sent",
        (_, true) => "failed",
        _ => "waiting",
    }))
}

impl Service {
    pub fn has_mail(&self) -> bool {
        self.config.mail.is_some()
    }

    /// Sends all that's due, and gives how many went out. However many do this at once, each is taken by one of them.
    pub fn send_mail(&self) -> Result<usize> {
        let Some(post) = self.config.mail.clone() else { return Ok(0) };
        let mut sent = 0;
        loop {
            let now = self.now();
            let q = "UPDATE mail SET taken = ?1, tries = tries + 1 WHERE id = (
                SELECT id FROM mail WHERE sent IS NULL AND failed IS NULL AND due <= ?1 AND (taken IS NULL OR taken < ?1 - ?2) ORDER BY due, rowid LIMIT 1
            ) RETURNING id, receiver, subject, text, tries";
            let one = self.store.db().query_row(q, params![now, SENDING], |r| {
                Ok((r.get::<_, String>(0)?, Mail { to: r.get(1)?, subject: r.get(2)?, text: r.get(3)? }, r.get::<_, i64>(4)?))
            }).optional()?;
            let Some((id, m, tries)) = one else { return Ok(sent) };
            let done = post.send(&id, &m);
            let db = self.store.db();
            match done {
                Ok(()) => {
                    // that it was sent is remembered for a while, but not what was in it
                    db.execute("UPDATE mail SET sent = ?, taken = NULL, receiver = '', subject = '', text = '' WHERE id = ?", params![self.now(), id])?;
                    sent += 1;
                }
                Err(e) => match AGAIN.get(tries as usize - 1).filter(|_| !e.for_good) {
                    Some(wait) => {
                        eprintln!("mail {id} wasn't sent, and is tried again: {}", e.why);
                        db.execute("UPDATE mail SET due = ?, taken = NULL WHERE id = ?", params![now + wait, id])?;
                    }
                    None => {
                        eprintln!("mail {id} wasn't sent, and isn't tried again: {}", e.why);
                        db.execute("UPDATE mail SET failed = ?, taken = NULL, receiver = '', subject = '', text = '' WHERE id = ?", params![now, id])?;
                    }
                },
            }
        }
    }
}

/// Sends for as long as the server runs.
pub async fn run(s: Arc<Service>) {
    while s.has_mail() {
        s.usable().await;
        let t = s.clone();
        if let Err(e) = tokio::task::spawn_blocking(move || t.send_mail()).await.map_err(|e| Error::Broken(e.to_string())).and_then(|r| r) {
            eprintln!("sending mail: {e}");
        }
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

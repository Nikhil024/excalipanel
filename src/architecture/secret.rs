//! Whether something in a text looks as if it let somebody in. Exports take out what could, as nobody asks there. Here a text is refused for it, so
//! it has to look like a value and not only stand where one could: `?country_code=DE`, `token=$TOKEN` and `Bearer <token>` are all fine.

use super::exchange::is_around;
use super::mentions;
use std::cell::Cell;

/// How keys of services begin.
const KEYS: [&str; 30] = [
    "exk_", "exa_", "whsec_", "sk-", "sk_", "pk_live_", "rk_", "ghp_", "gho_", "ghs_", "ghu_", "ghr_", "github_pat_", "glpat-", "xoxb-", "xoxp-", "xoxa-", "xoxr-", "xapp-", "AIza", "eyJ", "npm_", "pypi-", "hf_", "SG.", "ya29.",
    "dckr_pat_", "dop_v1_", "shpat_", "AGE-SECRET-KEY-",
];
/// What a password is called. Anything that isn't a plain word is one behind these.
const PASSWORDS: [&str; 6] = ["password", "passwort", "passwd", "pwd", "passphrase", "kennwort"];
/// These are said of much else too, so what's behind them has to look like nothing that somebody thought of.
const OTHERS: [&str; 13] = ["secret", "token", "apikey", "api_key", "api-key", "api key", "access_key", "access-key", "accesskey", "accountkey", "private_key", "secret_key", "signature"];
/// How something is kept or signed, which has digits in it like a password.
const WAYS: [&str; 15] = ["argon2", "sha1", "sha2", "sha3", "sha5", "sha-", "md5", "pbkdf2", "bcrypt", "scrypt", "base64", "aes", "rsa", "oauth", "utf"];

/// A part without signs in it that nobody would have thought of.
fn is_random(s: &str) -> bool {
    s.split(|c: char| !c.is_ascii_alphanumeric()).any(|p| p.len() >= 10 && p.contains(|c: char| c.is_ascii_digit()) && p.contains(|c: char| c.is_ascii_alphabetic()))
}

/// Something that stands for a value, such as `$TOKEN`, `<key>` or `env.KEY`.
fn stands_for(v: &str) -> bool {
    v.starts_with(['$', '<', '{', '%', '*', '[', '(']) || v.contains(['(', '<']) || v.contains("env.") || v.contains("://") || v.contains("...") || v.contains('…')
}

/// Whether it's what somebody would type as a password.
fn is_password(v: &str) -> bool {
    let low = v.to_lowercase();
    v.chars().count() >= 6 && v.contains(char::is_alphabetic) && v.contains(|c: char| c.is_ascii_digit() || matches!(c, '!' | '@' | '#' | '$' | '^' | '&' | '+' | '=' | '?')) && !stands_for(v) && !WAYS.iter().any(|w| low.starts_with(w))
}

fn is_key(w: &str) -> bool {
    let starts = |i: usize| !w[..i].ends_with(|c: char| c.is_ascii_alphanumeric());
    // those of one provider are only capitals and digits, 16 of them
    let plain = |k: &str| w.match_indices(k).any(|(i, _)| starts(i) && w[i + 4..].bytes().take_while(|b| b.is_ascii_uppercase() || b.is_ascii_digit()).count() >= 16);
    if plain("AKIA") || plain("ASIA") {
        return true;
    }
    KEYS.iter().any(|k| w.match_indices(k).any(|(i, _)| {
        let v = w[i..].split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | '-' | '.' | '/' | '+')).next().unwrap_or_default();
        starts(i) && v.len() > 18 && is_random(&v[k.len()..])
    }))
}

/// Who signs in there, in front of the name of a server.
fn signs_in(address: &str) -> bool {
    let host = address.split(['/', '?', '#']).next().unwrap_or_default();
    host.rsplit_once('@').is_some_and(|(who, _)| match who.split_once(':') {
        Some((_, p)) => is_password(p) || is_random(p),
        None => is_random(who),
    })
}

/// Whether an address has a value in it that only whoever it's for should have, such as in `?sig=…`.
fn lets_in(address: &str) -> bool {
    const NAMES: [&str; 6] = ["key", "code", "sig", "session", "auth", "credential"];
    address.split(['?', '#', '&', ';']).skip(1).filter_map(|p| p.split_once('=')).any(|(n, v)| v.len() >= 16 && is_random(v) && NAMES.iter().any(|w| n.to_ascii_lowercase().ends_with(w)))
}

/// What's behind a word such as `password` and a sign or a word that says what it is.
fn behind<'a>(text: &'a str, low: &str, word: &str, all: &mut dyn FnMut(&'a str) -> bool) -> bool {
    low.match_indices(word).any(|(i, _)| {
        let rest = text[i + word.len()..].trim_start_matches(['"', '\'', '`', '*']).trim_start_matches(' ');
        let said = ["=", ":", "is ", "ist ", "lautet "].iter().find_map(|s| rest.strip_prefix(s));
        let v = said.map(|r| r.trim_start_matches([' ', '*', '>']).trim_start_matches(['"', '\'', '`']));
        v.is_some_and(|v| all(v.split(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '`' | ',' | ';')).next().unwrap_or_default().trim_end_matches(['.', ')', '*'])))
    })
}

fn is_in(s: &str) -> bool {
    if s.contains("-----BEGIN ") && s.contains("PRIVATE KEY") {
        return true;
    }
    if s.split(is_around).any(|w| is_key(w) || lets_in(w)) || s.split("://").skip(1).any(signs_in) {
        return true;
    }
    // the same length, so that a place in one is the same in the other
    let low = s.to_ascii_lowercase();
    PASSWORDS.iter().any(|w| behind(s, &low, w, &mut |v| is_password(v)))
        || OTHERS.iter().any(|w| behind(s, &low, w, &mut |v| !stands_for(v) && is_random(v)))
        || ["bearer ", "basic "].iter().any(|w| low.match_indices(w).any(|(i, _)| s[i + w.len()..].split(is_around).next().is_some_and(|v| v.len() >= 16 && is_random(v))))
}

/// Whether there's something in it that looks like a key or a password.
pub fn has_one(s: &str) -> bool {
    let found = Cell::new(false);
    // an id that's in there could look like anything
    mentions::beside(s, &|t| {
        found.set(found.get() || is_in(t));
        t.into()
    });
    found.get()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lets_somebody_in_is_told_from_what_is_said_about_it() {
        for s in [
            "The key is ghp_abcdefghijklmnopqrstuvwxyz0123456789", "sk-abcdefghijklmnopqrstuvwxyz012345", "sk-proj-Ab3dEf6hIj9kLmNo-x", concat!("TOKEN=gl", "pat-a1B2c3D4e5F6g7H8i9J0"), "AKIAABCDEFGHIJKLMNOP", "xoxb-123456789012-a1b2c3d4e5f6",
            "https://example.com/?token=abcdef0123456789abcdef", "postgres://shop:hunter2x@db.internal/orders", "https://files.example.com/a?sig=Ab3dEf6hIj9kLmNoPq", "https://a1b2c3d4e5f6@github.com/shop/web", "The password is hunter2", "password: Tr0ub4dor&3", "**Password:** `correct!horse`",
            "db_password = \"s3cr3t!\"", "Das Passwort lautet sommer2026", "AccountKey=abcdefgh12345678ijkl==;", "client_secret: 'abcd1234efgh5678'", "Authorization: Bearer abcdef0123456789abcdef",
            "-----BEGIN RSA PRIVATE KEY-----\nMIIE", "Sign in with eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.abc",
        ] {
            assert!(has_one(s), "{s}");
        }
        for s in [
            "Ask https://api.example.com/rates?country_code=DE before", "It comes back to /callback?code=…&state=… then", "https://api.example.com/v1?api_key=<key>", "https://api.example.com/v1?token=$TOKEN", "https://example.com/pages#session=3",
            "https://example.com/list?sort_key=name&zip_code=12345", "sk-learn-compatible-estimators are slow", "sk_buff_head_init_class of the kernel", "npm_config_cache_directory_path has to be set", "ASIA-PACIFIC-REGION-CLUSTER",
            "postgres://user:password@localhost/orders", "redis://$USER:$PASSWORD@cache", "Passwords: at least 12 characters", "password: argon2id, and sha256 before", "The password is hashed with argon2", "The password is in the vault",
            "token: a JWT, signed with RS256", "secret: kept in Vault under orders/payment", "Authorization: Bearer <token>", "password: process.env.DB_PASSWORD1", "password = os.getenv(\"DB_PASS1\")", "The token is valid for 15 minutes",
            "[Order service](record:object/eyJhbGciOiJIUzI1NiJ9abcdef01)", "api key: one for each shop", "Write to ann@example.com", "token=…", "ß password", "İ password: x",
        ] {
            assert!(!has_one(s), "{s}");
        }
    }
}

//! Secrets that only this user can read back, on this computer: encrypted with a key that
//! the desktop's keyring keeps.

use aws_lc_rs::aead::{AES_256_GCM, Aad, NONCE_LEN, Nonce, RandomizedNonceKey};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use secret_service::EncryptionType;
use secret_service::blocking::SecretService;
use std::collections::HashMap;
use std::sync::Mutex;

type Key = [u8; 32];

/// The key in the keyring. `make` puts one there if there's none yet.
fn key(make: bool) -> Option<Key> {
    static KNOWN: Mutex<Option<Key>> = Mutex::new(None);
    let mut known = KNOWN.lock().ok()?;
    if known.is_none() {
        *known = ask_keyring(make).ok().flatten();
    }
    *known
}

fn ask_keyring(make: bool) -> Result<Option<Key>, secret_service::Error> {
    let about = HashMap::from([("application", crate::identity::ID), ("use", "saved keys")]);
    let service = SecretService::connect(EncryptionType::Dh)?;
    let found = service.search_items(about.clone())?;
    let item = match (found.unlocked.into_iter().next(), found.locked.into_iter().next()) {
        (Some(i), _) => Some(i),
        (None, Some(i)) => {
            // the desktop asks for the password
            i.unlock()?;
            Some(i)
        }
        _ => None,
    };
    if let Some(i) = item {
        return Ok(i.get_secret()?.try_into().ok());
    }
    if !make {
        return Ok(None);
    }
    let new: Key = rand::random();
    let place = service.get_default_collection()?;
    if place.is_locked()? {
        place.unlock()?;
    }
    place.create_item(crate::identity::NAME, about, &new, true, "application/octet-stream")?;
    Ok(Some(new))
}

fn encrypt(key: &Key, s: &str) -> Option<String> {
    let key = RandomizedNonceKey::new(&AES_256_GCM, key).ok()?;
    let mut data = s.as_bytes().to_vec();
    let nonce = key.seal_in_place_append_tag(Aad::empty(), &mut data).ok()?;
    Some(STANDARD.encode([&nonce.as_ref()[..], &data].concat()))
}

fn decrypt(key: &Key, s: &str) -> Option<String> {
    let all = STANDARD.decode(s).ok()?;
    let (nonce, data) = all.split_at_checked(NONCE_LEN)?;
    let key = RandomizedNonceKey::new(&AES_256_GCM, key).ok()?;
    let mut data = data.to_vec();
    let plain = key.open_in_place(Nonce::try_assume_unique_for_key(nonce).ok()?, Aad::empty(), &mut data).ok()?;
    String::from_utf8(plain.to_vec()).ok()
}

pub fn lock(s: &str) -> Option<String> {
    encrypt(&key(true)?, s)
}

pub fn unlock(s: &str) -> Option<String> {
    decrypt(&key(false)?, s)
}

#[test]
fn secrets_come_back() {
    let key = rand::random();
    let locked = encrypt(&key, "sk-test").unwrap();
    assert!(!locked.contains("sk-test") && !STANDARD.decode(&locked).unwrap().windows(7).any(|w| w == b"sk-test"));
    assert_eq!(decrypt(&key, &locked).as_deref(), Some("sk-test"));
    assert_ne!(encrypt(&key, "sk-test"), Some(locked.clone()));
    assert_eq!(decrypt(&rand::random(), &locked), None);
    for s in ["bm9uc2Vuc2U=", "", "?"] {
        assert_eq!(decrypt(&key, s), None);
    }
}

//! Secrets of others that the server needs as they are, such as the address of a channel or a token that reads a cluster. They're encrypted with a key that's
//! made from the one in `webhooks.key`. That's in none of the backups, so whoever finds one of those can't do anything with them.

use crate::crypt::DataKey;
use crate::error::{Error, Result};
use crate::hooks::mac;
use crate::Service;
use zeroize::Zeroizing;

impl Service {
    pub(crate) fn sealing(&self, make: bool) -> Result<Option<DataKey>> {
        let Some(k) = self.hook_key(make)? else { return Ok(None) };
        let b: [u8; 32] = mac(&k, b"what others gave us to keep").try_into().map_err(|_| Error::Broken("a key has another length".into()))?;
        Ok(Some(DataKey::of(b)))
    }

    /// Encrypts one. `of` says what it's for, so that none can be put in the place of another.
    pub(crate) fn sealed(&self, of: &str, secret: &str) -> Result<String> {
        let k = self.sealing(true)?.ok_or_else(|| Error::Broken("there's no key for secrets".into()))?;
        Ok(k.seal(of, secret.as_bytes()))
    }

    /// Gives it back. Nothing if the key isn't there any more, or is another one.
    pub(crate) fn unsealed(&self, of: &str, sealed: &str) -> Result<Option<Zeroizing<String>>> {
        let Some(k) = self.sealing(false)? else { return Ok(None) };
        Ok(k.unseal(of, sealed).and_then(|b| String::from_utf8(b.to_vec()).ok()).map(Zeroizing::new))
    }
}

//! In a page there's no need to wait for a browser: whoever sees it is signed in at the server already, or signs in there in another tab.

use super::Account;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

pub struct Waiting {
    pub had: Option<String>,
    pub url: String,
    pub given_up: Arc<AtomicBool>,
}

impl Waiting {
    pub fn begin(server: &str, _: bool) -> std::io::Result<Waiting> {
        Ok(Waiting { had: None, url: format!("{server}/sign-in"), given_up: Arc::default() })
    }

    pub fn finish(self) -> Result<Account, String> {
        Err(String::new())
    }
}

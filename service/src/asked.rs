//! Who asks, for whatever answers a request.

use crate::api::{App, me};
use crate::error::{Error, Result};
use crate::identity::Me;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;

/// Somebody who's signed in. What changes something was looked at for the header that only pages of this server send.
pub struct Who(pub Me);

impl FromRequestParts<App> for Who {
    type Rejection = Error;
    async fn from_request_parts(p: &mut Parts, s: &App) -> Result<Who> {
        Ok(Who(me(s, &p.headers, &p.method).await?))
    }
}

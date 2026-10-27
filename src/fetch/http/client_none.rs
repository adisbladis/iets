//! The network half of [`super`] on a platform without sockets, and in a build
//! without the `http` feature: `file:` URLs still work, and any other URL fails
//! when it is fetched. Without the feature the failure is a refused download,
//! as `IETS_OFFLINE` refuses one.

use std::io::Read;

use super::{Limits, bad, get_or_read};
use crate::error::{Error, Result};

pub(super) fn fetch(
    url: &str,
    _: &[(String, String)],
    _: Option<Vec<u8>>,
    _: Limits,
    _: impl FnOnce(Box<dyn Read>, &[String]) -> Result<u64>,
) -> Result<u64> {
    if cfg!(target_os = "wasi") {
        return Err(bad(url, "this platform has no network"));
    }
    Err(Error::Offline(format!(
        "cannot fetch '{}': iets is built without the http feature",
        super::shown(url)
    )))
}

/// [`get`], with no connection to keep.
pub struct Kept;

impl Kept {
    pub fn new() -> Result<Kept> {
        Ok(Kept)
    }

    /// The body of `url`.
    pub fn get(&mut self, url: &str, limits: Limits) -> Result<Vec<u8>> {
        let mut body = Vec::new();
        get_or_read(url, &[], limits, false, &mut body)?;
        Ok(body)
    }
}

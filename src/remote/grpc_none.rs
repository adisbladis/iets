//! The `grpc://` store on a platform without sockets, and in a build without
//! the `grpc` feature: the URL still parses and the wire formats other stores
//! share still work, and opening the store fails.

#[path = "grpc/config.rs"]
mod config;
#[path = "grpc/drvwire.rs"]
pub mod drvwire;

pub use config::GrpcConfig;

use crate::build::backend::Backend;
use crate::error::{Error, Result};
use crate::remote::worker::Options;

pub fn open(cfg: &GrpcConfig, _options: &Options) -> Result<Box<dyn Backend>> {
    if cfg!(target_os = "wasi") {
        return Err(Error::Usage(format!(
            "cannot open '{}': this platform has no network",
            cfg.url()
        )));
    }
    Err(Error::Unsupported(format!(
        "cannot open '{}': iets is built without the grpc feature",
        cfg.url()
    )))
}

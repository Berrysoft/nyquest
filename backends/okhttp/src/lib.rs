//! <style>
//! .rustdoc-hidden { display: none; }
//! </style>

#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "async")]
mod r#async;
#[cfg(feature = "blocking")]
mod blocking;
mod client;
mod jvm;
mod response;

/// The backend implementation using OkHttp.
pub struct OkHttpBackend;

/// Registers the backend as global default.
pub fn register() {
    nyquest_interface::register_backend(OkHttpBackend);
}

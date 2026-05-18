//! # Connector Hub — 中国生态连接器

pub mod auth;
pub mod providers;
pub mod registry;
pub mod shared;
pub mod traits;
pub mod types;

pub use registry::{all_providers, get_provider, register_provider};
pub use traits::Connector;
pub use types::*;

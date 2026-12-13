#![forbid(unsafe_code)]
#![doc = include_str!("../README.md")]

pub mod auth;
pub mod batch;
mod connection;
pub mod login;
pub mod nbt;
pub mod protocol;
pub mod query;
pub mod realms;
pub mod resource;
pub mod service;
pub mod text;
pub mod transport;

pub use connection::*;
pub use rs_nethernet as nethernet;

#![forbid(unsafe_code)]

//! Deterministic engine state and read-only Gold Edition data adapters.
pub mod assets;
pub mod logistics;
pub mod render;
pub mod roads;
pub mod sim;
pub mod world;

#[cfg(test)]
mod profile;

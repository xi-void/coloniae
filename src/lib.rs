#![forbid(unsafe_code)]

//! Coloniae II is an independent native Rust strategy game engine compatible
//! with The Settlers II Gold Edition.

pub const DISPLAY_NAME: &str = "Coloniae II";
pub const SUBTITLE: &str = "Vexilla · Viae · Vici";

pub mod assets;
pub mod logistics;
pub mod render;
pub mod roads;
pub mod sim;
pub mod storage;
pub mod world;

#[cfg(test)]
mod profile;

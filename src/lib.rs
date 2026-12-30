pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub mod model;
pub mod document;
pub mod sample;

pub mod mesh_edit;

pub mod constraints;
pub mod clipping;

pub mod mixing;

pub mod fidelity;
pub mod artist_samples;

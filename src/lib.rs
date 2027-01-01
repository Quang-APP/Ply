pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub mod model;
pub mod document;
pub mod sample;

pub mod mesh_edit;
pub mod rigging;
pub mod sway;
pub mod clips;
pub mod templates;
pub mod film;
pub mod godot;

pub mod constraints;
pub mod clipping;

pub mod mixing;

pub mod fidelity;
pub mod artist_samples;

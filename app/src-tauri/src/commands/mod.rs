//! Tauri IPC commands. Business rules live in `repo` and `services`; commands only own the
//! transaction boundary and the app state.

pub mod beers;
pub mod catalog;
pub mod export;
pub mod import;
pub mod items;
pub mod photos;
pub mod settings;
pub mod stats;
pub mod trash;

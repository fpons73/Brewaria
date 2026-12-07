//! Tauri IPC commands. Business rules live in `repo` and `services`; commands only own the
//! transaction boundary and the app state.

pub mod photos;

//! Library of draft types for `single_track_train_junction.qnt`.
//!
//! The types and the pure layout functions live in `src/junction_participants`.
//! The four `choose_*` coordination actions are ported there, on `grant` and `discard`.
//! `src/app/main.rs` builds one initial state.
//! `src/app/driver.rs` replays Quint traces through those actions.

mod junction_participants;

pub use junction_participants::*;

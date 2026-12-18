//! Library of draft types for `single_track_train_junction.qnt`.
//!
//! The library modules live under `src/lib`. Cargo still roots the crate at
//! this file, so each module is pointed there with `path`.
//!
//! The types and the pure layout functions live in `src/lib/junction_participants`.
//! The four `choose_*` coordination actions are ported there, on `grant` and `discard`.
//! `advance` tries those four for a train the caller supplies.
//! `src/lib/scheduler.rs` chooses that train. `RoundRobin` is one such policy.
//! `src/bin/single_track_train_junction.rs` selects a scheduling policy and emits one run.
//! `src/bin/displayboard.rs` draws the junction from `display_reports` lines.
//! `src/bin/driver/main.rs` replays Quint traces through those actions.

#[path = "lib/junction_participants/mod.rs"]
mod junction_participants;

#[path = "lib/scheduler.rs"]
mod scheduler;

#[path = "lib/display_feed.rs"]
mod display_feed;

pub use display_feed::{display_report, display_reports, DISPLAY_SOCKET};
pub use junction_participants::*;
pub use scheduler::{
    all_speeding, RoundRobin, RunTrace, ScheduleStep, ScheduledJunction, Scheduler,
};

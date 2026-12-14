//! Library of draft types for `single_track_train_junction.qnt`.
//!
//! The types and the pure layout functions live in `src/junction_participants`.
//! The four `choose_*` coordination actions are ported there, on `grant` and `discard`.
//! `advance` tries those four for a train the caller supplies.
//! `src/scheduler.rs` chooses that train. `RoundRobin` is one such policy.
//! `src/app/main.rs` selects a scheduling policy and emits one run through a function pointer.
//! `src/app/driver.rs` replays Quint traces through those actions.

mod junction_participants;
mod scheduler;

pub use junction_participants::*;
pub use scheduler::{
    RoundRobin, RunTrace, ScheduleStep, ScheduledJunction, Scheduler, all_speeding,
};

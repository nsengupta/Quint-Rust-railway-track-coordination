//! A replaceable choice of which enabled train moves next.
//!
//! The Quint script leaves that choice as `oneOf` constrained by strong fairness.
//! `RoundRobin` is one Rust policy that meets the assumption. It is not part of
//! the verified specification.

use crate::{ActionDisabled, Destinations, Junction, Train, TrainState, TRAINS};

/// Picks the next train from those for which `Junction::advance` is enabled.
///
/// The returned train is one of `enabled`, or `None` when `enabled` is empty.
pub trait Scheduler {
    fn pick(&mut self, enabled: &[Train]) -> Option<Train>;
}

/// Walks `TRAINS` in order, starting one past the train that last moved.
///
/// An enabled train is chosen at least once every four decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundRobin {
    next: usize,
}

impl RoundRobin {
    pub fn new() -> Self {
        Self { next: 0 }
    }
}

impl Default for RoundRobin {
    fn default() -> Self {
        Self::new()
    }
}

impl Scheduler for RoundRobin {
    fn pick(&mut self, enabled: &[Train]) -> Option<Train> {
        if enabled.is_empty() {
            return None;
        }
        for offset in 0..TRAINS.len() {
            let index = (self.next + offset) % TRAINS.len();
            let train = TRAINS[index];
            if enabled.contains(&train) {
                self.next = (index + 1) % TRAINS.len();
                return Some(train);
            }
        }
        None
    }
}

/// One decision of a scheduled junction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleStep {
    Moved(Train),
    Idle,
}

/// The junction plus a scheduler. The scheduler is chosen by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduledJunction<S> {
    junction: Junction,
    scheduler: S,
}

impl<S> ScheduledJunction<S> {
    pub fn new(junction: Junction, scheduler: S) -> Self {
        Self {
            junction,
            scheduler,
        }
    }

    pub fn junction(self) -> Junction
    where
        S: Copy,
    {
        self.junction
    }
}

impl<S: Scheduler> ScheduledJunction<S> {
    /// Moves the train the scheduler picks. `Idle` when no train can advance.
    pub fn step(&mut self) -> ScheduleStep {
        let mut enabled = Vec::with_capacity(TRAINS.len());
        for train in TRAINS {
            if self.junction.advance(train).is_ok() {
                enabled.push(train);
            }
        }
        let Some(train) = self.scheduler.pick(&enabled) else {
            return ScheduleStep::Idle;
        };
        match self.junction.advance(train) {
            Ok(next) => {
                self.junction = next;
                ScheduleStep::Moved(train)
            }
            Err(ActionDisabled) => ScheduleStep::Idle,
        }
    }
}

/// Every train has left the coordination area.
pub fn all_speeding(junction: Junction) -> bool {
    TRAINS
        .into_iter()
        .all(|train| junction.train_is_in_state.get(train) == TrainState::IS_SPEEDING)
}

/// States recorded while a scheduled junction runs.
///
/// `frames[0]` is the initial state. Each later frame follows one entry of `moves`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunTrace {
    pub destinations: Destinations,
    pub frames: Vec<[TrainState; 4]>,
    pub moves: Vec<Train>,
}

impl<S: Scheduler> ScheduledJunction<S> {
    /// Runs until no train can move, or until `limit` moves have been made.
    /// The trace is data. The caller decides how to emit it.
    pub fn run_until_idle(&mut self, limit: usize) -> RunTrace {
        let mut trace = RunTrace {
            destinations: self.junction.destination,
            frames: vec![places(self.junction)],
            moves: Vec::new(),
        };
        for _ in 0..limit {
            match self.step() {
                ScheduleStep::Idle => break,
                ScheduleStep::Moved(train) => {
                    trace.moves.push(train);
                    trace.frames.push(places(self.junction));
                }
            }
        }
        trace
    }
}

fn places(junction: Junction) -> [TrainState; 4] {
    TRAINS.map(|train| junction.train_is_in_state.get(train))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BypassId, Destination, Destinations, Direction, SidingId};

    fn started() -> Junction {
        Junction::initial(Destinations {
            train_n: Destination::GoingTo(Direction::E),
            train_s: Destination::GoingTo(Direction::N),
            train_e: Destination::GoingTo(Direction::W),
            train_w: Destination::GoingTo(Direction::N),
        })
        .expect("legal destinations")
    }

    #[test]
    fn round_robin_serves_an_enabled_train_within_four_turns() {
        let mut scheduler = RoundRobin::new();
        let enabled = [Train::TrainN, Train::TrainE];
        let mut picks = Vec::new();
        for _ in 0..8 {
            picks.push(scheduler.pick(&enabled).expect("a train is enabled"));
        }
        for window in picks.windows(4) {
            assert!(window.contains(&Train::TrainN));
            assert!(window.contains(&Train::TrainE));
        }
    }

    #[test]
    fn empty_enabled_set_picks_nothing() {
        let mut scheduler = RoundRobin::new();
        assert_eq!(scheduler.pick(&[]), None);
    }

    #[test]
    fn scheduled_steps_follow_train_order() {
        let mut run = ScheduledJunction::new(started(), RoundRobin::new());
        assert_eq!(run.step(), ScheduleStep::Moved(Train::TrainN));
        assert_eq!(run.step(), ScheduleStep::Moved(Train::TrainS));
        assert_eq!(run.step(), ScheduleStep::Moved(Train::TrainE));
        assert_eq!(run.step(), ScheduleStep::Moved(Train::TrainW));
    }

    #[test]
    fn round_robin_sample_run_ends_with_every_train_speeding() {
        use ScheduleStep::Moved;
        use Train::{TrainE, TrainN, TrainS, TrainW};
        use TrainState::{IS_APPROACHING, IS_CROSSING, IS_IN_BYPASS, IS_IN_SIDING, IS_SPEEDING};

        let approaching = IS_APPROACHING;
        let speeding = IS_SPEEDING;
        let trace = [
            (
                Moved(TrainN),
                [
                    IS_IN_SIDING(SidingId::N_SIDING),
                    approaching,
                    approaching,
                    approaching,
                ],
            ),
            (
                Moved(TrainS),
                [
                    IS_IN_SIDING(SidingId::N_SIDING),
                    IS_CROSSING,
                    approaching,
                    approaching,
                ],
            ),
            (
                Moved(TrainE),
                [
                    IS_IN_SIDING(SidingId::N_SIDING),
                    IS_CROSSING,
                    IS_IN_SIDING(SidingId::E_SIDING),
                    approaching,
                ],
            ),
            (
                Moved(TrainW),
                [
                    IS_IN_SIDING(SidingId::N_SIDING),
                    IS_CROSSING,
                    IS_IN_SIDING(SidingId::E_SIDING),
                    IS_IN_SIDING(SidingId::W_SIDING),
                ],
            ),
            (
                Moved(TrainN),
                [
                    IS_IN_BYPASS(BypassId::N_E),
                    IS_CROSSING,
                    IS_IN_SIDING(SidingId::E_SIDING),
                    IS_IN_SIDING(SidingId::W_SIDING),
                ],
            ),
            (
                Moved(TrainS),
                [
                    IS_IN_BYPASS(BypassId::N_E),
                    speeding,
                    IS_IN_SIDING(SidingId::E_SIDING),
                    IS_IN_SIDING(SidingId::W_SIDING),
                ],
            ),
            (
                Moved(TrainE),
                [
                    IS_IN_BYPASS(BypassId::N_E),
                    speeding,
                    IS_CROSSING,
                    IS_IN_SIDING(SidingId::W_SIDING),
                ],
            ),
            (
                Moved(TrainW),
                [
                    IS_IN_BYPASS(BypassId::N_E),
                    speeding,
                    IS_CROSSING,
                    IS_IN_BYPASS(BypassId::N_W),
                ],
            ),
            (
                Moved(TrainE),
                [
                    IS_IN_BYPASS(BypassId::N_E),
                    speeding,
                    speeding,
                    IS_IN_BYPASS(BypassId::N_W),
                ],
            ),
            (
                Moved(TrainW),
                [IS_IN_BYPASS(BypassId::N_E), speeding, speeding, speeding],
            ),
            (Moved(TrainN), [speeding, speeding, speeding, speeding]),
            (ScheduleStep::Idle, [speeding, speeding, speeding, speeding]),
        ];

        let mut run = ScheduledJunction::new(started(), RoundRobin::new());
        for (step, places_after) in trace {
            assert_eq!(run.step(), step);
            assert_eq!(super::places(run.junction()), places_after);
            assert!(run.junction().coordination_invariant());
        }
        assert!(all_speeding(run.junction()));
    }

    #[test]
    fn coordination_invariants_hold_on_every_step_of_a_run() {
        let mut run = ScheduledJunction::new(started(), RoundRobin::new());
        assert!(run.junction().coordination_invariant());
        for _ in 0..32 {
            if run.step() == ScheduleStep::Idle {
                break;
            }
            assert!(run.junction().coordination_invariant());
        }
        assert!(all_speeding(run.junction()));
        assert!(run.junction().coordination_invariant());
    }

    #[test]
    fn run_until_idle_records_each_frame_and_ends_speeding() {
        let mut run = ScheduledJunction::new(started(), RoundRobin::new());
        let trace = run.run_until_idle(32);
        assert_eq!(trace.frames.len(), trace.moves.len() + 1);
        assert_eq!(
            trace.frames.last().copied(),
            Some(super::places(run.junction()))
        );
        assert!(all_speeding(run.junction()));
    }

    #[test]
    fn idle_when_every_train_is_speeding() {
        let mut junction = started();
        for train in TRAINS {
            junction
                .train_is_in_state
                .set(train, TrainState::IS_SPEEDING);
        }
        let mut run = ScheduledJunction::new(junction, RoundRobin::new());
        assert_eq!(run.step(), ScheduleStep::Idle);
        assert!(all_speeding(run.junction()));
    }
}

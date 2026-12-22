// Copyright 2026 Nirmalya Sengupta
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Chooses which enabled train moves next. `RoundRobin` is one such policy.

use crate::{ActionDisabled, Destinations, Junction, Train, TrainState, TRAINS};

pub trait Scheduler {
    fn pick(&mut self, enabled: &[Train]) -> Option<Train>;
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleStep {
    Moved(Train),
    Idle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledJunction<S> {
    junction: Junction,
    scheduler: S,
    enabled: Vec<Train>,
}

pub fn all_speeding(junction: Junction) -> bool {
    TRAINS
        .into_iter()
        .all(|train| junction.train_is_in_state.get(train) == TrainState::IS_SPEEDING)
}

/// `frames[0]` is the initial state. Each later frame follows one entry of `moves`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunTrace {
    pub destinations: Destinations,
    pub frames: Vec<[TrainState; 4]>,
    pub moves: Vec<Train>,
}

impl<S: Scheduler> ScheduledJunction<S> {
    pub fn new(junction: Junction, scheduler: S) -> Self {
        Self {
            junction,
            scheduler,
            enabled: Vec::with_capacity(TRAINS.len()),
        }
    }

    pub fn junction(&self) -> Junction {
        self.junction
    }

    pub fn step(&mut self) -> ScheduleStep {
        // Allocated once in new. clear keeps that capacity for the next step.
        self.enabled.clear();
        for train in TRAINS {
            if self.junction.can_advance(train) {
                self.enabled.push(train);
            }
        }
        let Some(train) = self.scheduler.pick(&self.enabled) else {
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

    pub fn run_until_idle(&mut self, limit: usize) -> RunTrace {
        let mut trace = RunTrace {
            destinations: self.junction.destination,
            frames: vec![train_states(self.junction)],
            moves: Vec::new(),
        };
        for _ in 0..limit {
            match self.step() {
                ScheduleStep::Idle => break,
                ScheduleStep::Moved(train) => {
                    trace.moves.push(train);
                    trace.frames.push(train_states(self.junction));
                }
            }
        }
        trace
    }
}

fn train_states(junction: Junction) -> [TrainState; 4] {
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
        for (step, states_after) in trace {
            assert_eq!(run.step(), step);
            assert_eq!(super::train_states(run.junction()), states_after);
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
            Some(super::train_states(run.junction()))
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

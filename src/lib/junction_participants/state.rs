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

use super::path::{path_for, path_uses_crossing, paths_contend, resources_of, MaybePath, Path};
use super::resource::{
    principal_track, BypassId, MaybeOccupiedBy, RailResource, SidingId, TrackId,
};
use super::train::{destination_is_legal, own_siding, source, Destination, Train, TRAINS};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)] // names match the Quint TrainState variants
pub enum TrainState {
    IS_APPROACHING,
    IS_IN_SIDING(SidingId),
    IS_IN_BYPASS(BypassId),
    IS_CROSSING,
    IS_SPEEDING,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrainStates {
    pub train_n: TrainState,
    pub train_s: TrainState,
    pub train_e: TrainState,
    pub train_w: TrainState,
}

impl TrainStates {
    pub const INITIAL: Self = Self {
        train_n: TrainState::IS_APPROACHING,
        train_s: TrainState::IS_APPROACHING,
        train_e: TrainState::IS_APPROACHING,
        train_w: TrainState::IS_APPROACHING,
    };

    pub fn get(self, t: Train) -> TrainState {
        match t {
            Train::TrainN => self.train_n,
            Train::TrainS => self.train_s,
            Train::TrainE => self.train_e,
            Train::TrainW => self.train_w,
        }
    }

    pub fn set(&mut self, t: Train, state: TrainState) {
        match t {
            Train::TrainN => self.train_n = state,
            Train::TrainS => self.train_s = state,
            Train::TrainE => self.train_e = state,
            Train::TrainW => self.train_w = state,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occupancy {
    pub n_track: MaybeOccupiedBy,
    pub e_track: MaybeOccupiedBy,
    pub s_track: MaybeOccupiedBy,
    pub w_track: MaybeOccupiedBy,
    pub n_e: MaybeOccupiedBy,
    pub n_w: MaybeOccupiedBy,
    pub s_e: MaybeOccupiedBy,
    pub s_w: MaybeOccupiedBy,
    pub n_siding: MaybeOccupiedBy,
    pub e_siding: MaybeOccupiedBy,
    pub s_siding: MaybeOccupiedBy,
    pub w_siding: MaybeOccupiedBy,
    pub crossing: MaybeOccupiedBy,
}

impl Occupancy {
    pub const INITIAL: Self = Self {
        n_track: MaybeOccupiedBy::None,
        e_track: MaybeOccupiedBy::None,
        s_track: MaybeOccupiedBy::None,
        w_track: MaybeOccupiedBy::None,
        n_e: MaybeOccupiedBy::None,
        n_w: MaybeOccupiedBy::None,
        s_e: MaybeOccupiedBy::None,
        s_w: MaybeOccupiedBy::None,
        n_siding: MaybeOccupiedBy::None,
        e_siding: MaybeOccupiedBy::None,
        s_siding: MaybeOccupiedBy::None,
        w_siding: MaybeOccupiedBy::None,
        crossing: MaybeOccupiedBy::None,
    };

    pub fn get(self, resource: RailResource) -> MaybeOccupiedBy {
        match resource {
            RailResource::Track(TrackId::N_TRACK) => self.n_track,
            RailResource::Track(TrackId::E_TRACK) => self.e_track,
            RailResource::Track(TrackId::S_TRACK) => self.s_track,
            RailResource::Track(TrackId::W_TRACK) => self.w_track,
            RailResource::Bypass(BypassId::N_E) => self.n_e,
            RailResource::Bypass(BypassId::N_W) => self.n_w,
            RailResource::Bypass(BypassId::S_E) => self.s_e,
            RailResource::Bypass(BypassId::S_W) => self.s_w,
            RailResource::Siding(SidingId::N_SIDING) => self.n_siding,
            RailResource::Siding(SidingId::E_SIDING) => self.e_siding,
            RailResource::Siding(SidingId::S_SIDING) => self.s_siding,
            RailResource::Siding(SidingId::W_SIDING) => self.w_siding,
            RailResource::CROSSING => self.crossing,
        }
    }

    pub fn set(&mut self, resource: RailResource, occupant: MaybeOccupiedBy) {
        match resource {
            RailResource::Track(TrackId::N_TRACK) => self.n_track = occupant,
            RailResource::Track(TrackId::E_TRACK) => self.e_track = occupant,
            RailResource::Track(TrackId::S_TRACK) => self.s_track = occupant,
            RailResource::Track(TrackId::W_TRACK) => self.w_track = occupant,
            RailResource::Bypass(BypassId::N_E) => self.n_e = occupant,
            RailResource::Bypass(BypassId::N_W) => self.n_w = occupant,
            RailResource::Bypass(BypassId::S_E) => self.s_e = occupant,
            RailResource::Bypass(BypassId::S_W) => self.s_w = occupant,
            RailResource::Siding(SidingId::N_SIDING) => self.n_siding = occupant,
            RailResource::Siding(SidingId::E_SIDING) => self.e_siding = occupant,
            RailResource::Siding(SidingId::S_SIDING) => self.s_siding = occupant,
            RailResource::Siding(SidingId::W_SIDING) => self.w_siding = occupant,
            RailResource::CROSSING => self.crossing = occupant,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Junction {
    pub train_is_in_state: TrainStates,
    pub resource_occupancy: Occupancy,
    pub destination: Destinations,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Destinations {
    pub train_n: Destination,
    pub train_s: Destination,
    pub train_e: Destination,
    pub train_w: Destination,
}

impl Destinations {
    pub fn get(self, t: Train) -> Destination {
        match t {
            Train::TrainN => self.train_n,
            Train::TrainS => self.train_s,
            Train::TrainE => self.train_e,
            Train::TrainW => self.train_w,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllegalDestination {
    pub train: Train,
    pub destination: Destination,
}

impl Junction {
    pub fn initial(destination: Destinations) -> Result<Self, IllegalDestination> {
        for t in [Train::TrainN, Train::TrainS, Train::TrainE, Train::TrainW] {
            match destination.get(t) {
                Destination::GoingTo(d) if destination_is_legal(t, d) => {}
                other => {
                    return Err(IllegalDestination {
                        train: t,
                        destination: other,
                    });
                }
            }
        }
        Ok(Self {
            train_is_in_state: TrainStates::INITIAL,
            resource_occupancy: Occupancy::INITIAL,
            destination,
        })
    }

    pub fn chosen_path(self, t: Train) -> MaybePath {
        match self.destination.get(t) {
            Destination::UNDECLARED => MaybePath::NoPath,
            Destination::GoingTo(d) => path_for(source(t), d),
        }
    }

    pub fn chosen_path_pair(self, t: Train) -> Option<Path> {
        match self.chosen_path(t) {
            MaybePath::SomePath(p) => Some(p),
            MaybePath::NoPath => None,
        }
    }

    pub fn resources_allowed(self, t: Train) -> Vec<RailResource> {
        let Some(p) = self.chosen_path_pair(t) else {
            return Vec::new();
        };
        let mut allowed = resources_of(p);
        if let TrainState::IS_IN_SIDING(_) = self.train_is_in_state.get(t) {
            allowed.push(RailResource::Siding(own_siding(t)));
        }
        allowed
    }

    pub fn contends_with(self, a: Train, b: Train) -> bool {
        match (self.chosen_path_pair(a), self.chosen_path_pair(b)) {
            (Some(pa), Some(pb)) => paths_contend(pa, pb),
            _ => false,
        }
    }

    pub fn resources_held_by(self, t: Train) -> Vec<RailResource> {
        RESOURCES
            .into_iter()
            .filter(|resource| self.resource_occupancy.get(*resource) == MaybeOccupiedBy::Some(t))
            .collect()
    }

    pub fn trains_occupy_only_their_routes(self) -> bool {
        TRAINS.iter().all(|&t| match self.chosen_path(t) {
            MaybePath::NoPath => self.resources_held_by(t).is_empty(),
            MaybePath::SomePath(p) => {
                let allowed = self.resources_allowed(t);
                self.resources_held_by(t)
                    .iter()
                    .all(|resource| allowed.contains(resource))
                    && (path_uses_crossing(p)
                        || self.resource_occupancy.get(RailResource::CROSSING)
                            != MaybeOccupiedBy::Some(t))
            }
        })
    }

    pub fn sidings_are_each_trains_own(self) -> bool {
        TRAINS.iter().all(|&t| match self.train_is_in_state.get(t) {
            TrainState::IS_IN_SIDING(siding) => siding == own_siding(t),
            _ => true,
        })
    }

    pub fn crossing_train_holds_principal_and_crossing(self) -> bool {
        TRAINS.iter().all(|&t| match self.train_is_in_state.get(t) {
            TrainState::IS_CROSSING => {
                let track = RailResource::Track(principal_track(source(t)));
                self.resource_occupancy.get(track) == MaybeOccupiedBy::Some(t)
                    && self.resource_occupancy.get(RailResource::CROSSING)
                        == MaybeOccupiedBy::Some(t)
            }
            _ => true,
        })
    }

    pub fn speeding_train_holds_nothing(self) -> bool {
        TRAINS.iter().all(|&t| match self.train_is_in_state.get(t) {
            TrainState::IS_SPEEDING => self.resources_held_by(t).is_empty(),
            _ => true,
        })
    }

    pub fn coordination_invariant(self) -> bool {
        self.trains_occupy_only_their_routes()
            && self.sidings_are_each_trains_own()
            && self.crossing_train_holds_principal_and_crossing()
            && self.speeding_train_holds_nothing()
    }
}

const RESOURCES: [RailResource; 13] = [
    RailResource::Track(TrackId::N_TRACK),
    RailResource::Track(TrackId::E_TRACK),
    RailResource::Track(TrackId::S_TRACK),
    RailResource::Track(TrackId::W_TRACK),
    RailResource::Bypass(BypassId::N_E),
    RailResource::Bypass(BypassId::N_W),
    RailResource::Bypass(BypassId::S_E),
    RailResource::Bypass(BypassId::S_W),
    RailResource::Siding(SidingId::N_SIDING),
    RailResource::Siding(SidingId::E_SIDING),
    RailResource::Siding(SidingId::S_SIDING),
    RailResource::Siding(SidingId::W_SIDING),
    RailResource::CROSSING,
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::junction_participants::direction::Direction;
    use crate::junction_participants::resource::SidingId;

    fn sample() -> Junction {
        Junction::initial(Destinations {
            train_n: Destination::GoingTo(Direction::E),
            train_s: Destination::GoingTo(Direction::E),
            train_e: Destination::GoingTo(Direction::W),
            train_w: Destination::GoingTo(Direction::S),
        })
        .expect("legal destinations")
    }

    #[test]
    fn siding_is_allowed_only_while_the_train_is_in_it() {
        let mut junction = sample();
        let before = junction.resources_allowed(Train::TrainN);
        assert!(before.iter().all(|r| !matches!(r, RailResource::Siding(_))));
        assert_eq!(
            junction.chosen_path_pair(Train::TrainN),
            Some(crate::junction_participants::path(
                Direction::N,
                Direction::E
            ))
        );

        junction
            .train_is_in_state
            .set(Train::TrainN, TrainState::IS_IN_SIDING(SidingId::N_SIDING));
        let after = junction.resources_allowed(Train::TrainN);
        assert!(after.contains(&RailResource::Siding(SidingId::N_SIDING)));
        assert_eq!(
            junction.chosen_path_pair(Train::TrainN),
            Some(crate::junction_participants::path(
                Direction::N,
                Direction::E
            ))
        );
    }

    #[test]
    fn contention_follows_the_paths() {
        let junction = sample();
        assert!(junction.contends_with(Train::TrainN, Train::TrainS));
        assert!(!junction.contends_with(Train::TrainN, Train::TrainW));
    }
}

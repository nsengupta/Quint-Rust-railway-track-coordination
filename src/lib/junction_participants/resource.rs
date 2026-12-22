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

use super::direction::Direction;
use super::train::Train;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)] // names match the Quint TrackID variants
pub enum TrackId {
    N_TRACK,
    E_TRACK,
    S_TRACK,
    W_TRACK,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)] // names match the Quint SidingID variants
pub enum SidingId {
    N_SIDING,
    E_SIDING,
    S_SIDING,
    W_SIDING,
}

/// `N_E` is one resource, shared by N→E and E→N.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)] // names match the Quint BypassID variants
pub enum BypassId {
    N_E,
    N_W,
    S_E,
    S_W,
}

pub const BYPASS_IDS: [BypassId; 4] = [BypassId::N_E, BypassId::N_W, BypassId::S_E, BypassId::S_W];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RailResource {
    Track(TrackId),
    Siding(SidingId),
    Bypass(BypassId),
    CROSSING,
}

/// Quint `Some(Train) | None`. `Some` here is the occupied case, not `Option::Some`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaybeOccupiedBy {
    Some(Train),
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BypassPair {
    pub first: BypassId,
    pub second: BypassId,
}

pub fn principal_track(d: Direction) -> TrackId {
    match d {
        Direction::N => TrackId::N_TRACK,
        Direction::E => TrackId::E_TRACK,
        Direction::S => TrackId::S_TRACK,
        Direction::W => TrackId::W_TRACK,
    }
}

pub fn bypasses_attached_to(track: TrackId) -> BypassPair {
    match track {
        TrackId::N_TRACK => BypassPair {
            first: BypassId::N_E,
            second: BypassId::N_W,
        },
        TrackId::E_TRACK => BypassPair {
            first: BypassId::N_E,
            second: BypassId::S_E,
        },
        TrackId::S_TRACK => BypassPair {
            first: BypassId::S_E,
            second: BypassId::S_W,
        },
        TrackId::W_TRACK => BypassPair {
            first: BypassId::N_W,
            second: BypassId::S_W,
        },
    }
}

pub fn pair_contains(pair: BypassPair, b: BypassId) -> bool {
    b == pair.first || b == pair.second
}

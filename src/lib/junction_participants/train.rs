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

use super::direction::{Direction, DIRECTIONS};
use super::resource::SidingId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Train {
    TrainN,
    TrainS,
    TrainE,
    TrainW,
}

pub const TRAINS: [Train; 4] = [Train::TrainN, Train::TrainS, Train::TrainE, Train::TrainW];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Destination {
    UNDECLARED,
    GoingTo(Direction),
}

pub fn source(t: Train) -> Direction {
    match t {
        Train::TrainN => Direction::N,
        Train::TrainE => Direction::E,
        Train::TrainS => Direction::S,
        Train::TrainW => Direction::W,
    }
}

pub fn legal_destinations(t: Train) -> [Direction; 3] {
    let origin = source(t);
    let mut out = [Direction::N; 3];
    let mut i = 0;
    for d in DIRECTIONS {
        if d != origin {
            out[i] = d;
            i += 1;
        }
    }
    out
}

pub fn destination_is_legal(t: Train, d: Direction) -> bool {
    legal_destinations(t).contains(&d)
}

pub fn own_siding(t: Train) -> SidingId {
    match t {
        Train::TrainN => SidingId::N_SIDING,
        Train::TrainE => SidingId::E_SIDING,
        Train::TrainS => SidingId::S_SIDING,
        Train::TrainW => SidingId::W_SIDING,
    }
}

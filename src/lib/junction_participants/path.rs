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
use super::resource::{principal_track, BypassId, RailResource};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Path {
    pub from: Direction,
    pub to: Direction,
}

pub fn path(origin: Direction, dest: Direction) -> Path {
    Path {
        from: origin,
        to: dest,
    }
}

pub fn all_paths() -> Vec<Path> {
    let mut paths = Vec::with_capacity(12);
    for origin in DIRECTIONS {
        for dest in DIRECTIONS {
            if origin != dest {
                paths.push(path(origin, dest));
            }
        }
    }
    paths
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaybePath {
    SomePath(Path),
    NoPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaybeBypass {
    SomeBypass(BypassId),
    NoBypass,
}

pub fn opposite(d: Direction) -> Direction {
    match d {
        Direction::N => Direction::S,
        Direction::S => Direction::N,
        Direction::E => Direction::W,
        Direction::W => Direction::E,
    }
}

pub fn bypass_between(a: Direction, b: Direction) -> MaybeBypass {
    use Direction::{E, N, S, W};
    use MaybeBypass::{NoBypass, SomeBypass};
    match (a, b) {
        (N, E) | (E, N) => SomeBypass(BypassId::N_E),
        (N, W) | (W, N) => SomeBypass(BypassId::N_W),
        (S, E) | (E, S) => SomeBypass(BypassId::S_E),
        (S, W) | (W, S) => SomeBypass(BypassId::S_W),
        _ => NoBypass,
    }
}

pub fn path_uses_crossing(p: Path) -> bool {
    p.to == opposite(p.from)
}

pub fn bypass_of(p: Path) -> MaybeBypass {
    if path_uses_crossing(p) {
        MaybeBypass::NoBypass
    } else {
        bypass_between(p.from, p.to)
    }
}

/// A siding is not included. It is held only while the train is `IS_IN_SIDING`.
pub fn resources_of(p: Path) -> Vec<RailResource> {
    let mut resources = vec![
        RailResource::Track(principal_track(p.from)),
        RailResource::Track(principal_track(p.to)),
    ];
    if path_uses_crossing(p) {
        resources.push(RailResource::CROSSING);
    } else if let MaybeBypass::SomeBypass(b) = bypass_of(p) {
        resources.push(RailResource::Bypass(b));
    }
    resources
}

pub fn paths_contend(p: Path, q: Path) -> bool {
    resources_of(p).iter().any(|r| resources_of(q).contains(r))
}

pub fn path_for(origin: Direction, dest: Direction) -> MaybePath {
    if origin == dest {
        MaybePath::NoPath
    } else {
        MaybePath::SomePath(path(origin, dest))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::junction_participants::resource::{RailResource, TrackId, BYPASS_IDS};
    use crate::junction_participants::train::{legal_destinations, source, TRAINS};

    #[test]
    fn every_legal_mission_has_a_path() {
        for t in TRAINS {
            for d in legal_destinations(t) {
                assert!(matches!(path_for(source(t), d), MaybePath::SomePath(_)));
            }
        }
    }

    #[test]
    fn through_paths_share_only_crossing() {
        let shared: Vec<_> = resources_of(path(Direction::N, Direction::S))
            .into_iter()
            .filter(|r| resources_of(path(Direction::E, Direction::W)).contains(r))
            .collect();
        assert_eq!(shared, vec![RailResource::CROSSING]);
    }

    #[test]
    fn corner_paths_share_a_principal() {
        assert!(paths_contend(
            path(Direction::N, Direction::E),
            path(Direction::S, Direction::E)
        ));
        assert!(!path_uses_crossing(path(Direction::N, Direction::E)));
        assert!(!path_uses_crossing(path(Direction::S, Direction::E)));
        assert!(resources_of(path(Direction::N, Direction::E))
            .contains(&RailResource::Track(TrackId::E_TRACK)));
    }

    #[test]
    fn sidings_are_outside_every_path() {
        for p in all_paths() {
            assert!(resources_of(p)
                .iter()
                .all(|r| !matches!(r, RailResource::Siding(_))));
        }
    }

    #[test]
    fn every_bypass_joins_two_directions() {
        for b in BYPASS_IDS {
            let n = all_paths()
                .into_iter()
                .filter(|p| resources_of(*p).contains(&RailResource::Bypass(b)))
                .count();
            assert_eq!(n, 2, "{b:?}");
        }
    }

    #[test]
    fn same_direction_has_no_path() {
        assert_eq!(path_for(Direction::N, Direction::N), MaybePath::NoPath);
    }

    #[test]
    fn opposite_directions_are_different_paths() {
        assert_ne!(
            path(Direction::N, Direction::S),
            path(Direction::S, Direction::N)
        );
    }
}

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

/// One id per physical bypass. `N_E` is the same resource for TrainN→E and TrainE→N.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(non_camel_case_types)] // names match the Quint BypassID variants
pub enum BypassId {
    N_E,
    N_W,
    S_E,
    S_W,
}

pub const BYPASS_IDS: [BypassId; 4] = [BypassId::N_E, BypassId::N_W, BypassId::S_E, BypassId::S_W];

/// Exclusive resources. Each key has capacity one.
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

/// The two bypasses that meet a principal track.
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

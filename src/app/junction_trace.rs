#![allow(non_camel_case_types)] // variant names are the Quint tags

//! The three Quint state variables, in the shape Quint Connect deserializes
//! from a trace. Built from a `Junction` after each replayed step and compared
//! with the specification state.

use std::collections::BTreeMap;

use serde::Deserialize;
use single_track_train_junction::{
    BypassId, Destination, Direction, Junction, MaybeOccupiedBy, RailResource, SidingId, TrackId,
    Train, TrainState, TRAINS,
};

/// Quint `Direction`. Also the `destN`, `destS`, `destE`, and `destW` picks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(tag = "tag", content = "value")]
pub(crate) enum WireDirection {
    N,
    E,
    S,
    W,
}

/// Quint `Train`. Also the `t` pick on each `choose_*` action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(tag = "tag", content = "value")]
pub(crate) enum WireTrain {
    TrainN,
    TrainS,
    TrainE,
    TrainW,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum WireDestination {
    UNDECLARED,
    GoingTo(WireDirection),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum WireTrackId {
    N_TRACK,
    E_TRACK,
    S_TRACK,
    W_TRACK,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum WireSidingId {
    N_SIDING,
    E_SIDING,
    S_SIDING,
    W_SIDING,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum WireBypassId {
    N_E,
    N_W,
    S_E,
    S_W,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum WireResource {
    Track(WireTrackId),
    Siding(WireSidingId),
    Bypass(WireBypassId),
    CROSSING,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum WireOccupied {
    Some(WireTrain),
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(tag = "tag", content = "value")]
enum WireTrainState {
    IS_APPROACHING,
    IS_IN_SIDING(WireSidingId),
    IS_IN_BYPASS(WireBypassId),
    IS_CROSSING,
    IS_SPEEDING,
}

/// Quint `train_is_in_state`, `resource_occupancy`, and `destination`.
#[derive(Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct JunctionTrace {
    train_is_in_state: BTreeMap<WireTrain, WireTrainState>,
    resource_occupancy: BTreeMap<WireResource, WireOccupied>,
    destination: BTreeMap<WireTrain, WireDestination>,
}

impl JunctionTrace {
    pub(crate) fn from_junction(junction: Junction) -> Self {
        let mut train_is_in_state = BTreeMap::new();
        let mut destination = BTreeMap::new();
        for train in TRAINS {
            train_is_in_state.insert(
                WireTrain::from(train),
                WireTrainState::from(junction.train_is_in_state.get(train)),
            );
            destination.insert(
                WireTrain::from(train),
                WireDestination::from(junction.destination.get(train)),
            );
        }

        let occupancy = junction.resource_occupancy;
        let mut resource_occupancy = BTreeMap::new();
        for resource in RESOURCES {
            resource_occupancy.insert(
                WireResource::from(resource),
                WireOccupied::from(occupancy.get(resource)),
            );
        }

        Self {
            train_is_in_state,
            resource_occupancy,
            destination,
        }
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

impl From<WireDirection> for Direction {
    fn from(direction: WireDirection) -> Self {
        match direction {
            WireDirection::N => Self::N,
            WireDirection::E => Self::E,
            WireDirection::S => Self::S,
            WireDirection::W => Self::W,
        }
    }
}

impl From<WireTrain> for Train {
    fn from(train: WireTrain) -> Self {
        match train {
            WireTrain::TrainN => Self::TrainN,
            WireTrain::TrainS => Self::TrainS,
            WireTrain::TrainE => Self::TrainE,
            WireTrain::TrainW => Self::TrainW,
        }
    }
}

impl From<Direction> for WireDirection {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::N => Self::N,
            Direction::E => Self::E,
            Direction::S => Self::S,
            Direction::W => Self::W,
        }
    }
}

impl From<Train> for WireTrain {
    fn from(train: Train) -> Self {
        match train {
            Train::TrainN => Self::TrainN,
            Train::TrainS => Self::TrainS,
            Train::TrainE => Self::TrainE,
            Train::TrainW => Self::TrainW,
        }
    }
}

impl From<Destination> for WireDestination {
    fn from(destination: Destination) -> Self {
        match destination {
            Destination::UNDECLARED => Self::UNDECLARED,
            Destination::GoingTo(direction) => Self::GoingTo(direction.into()),
        }
    }
}

impl From<TrackId> for WireTrackId {
    fn from(id: TrackId) -> Self {
        match id {
            TrackId::N_TRACK => Self::N_TRACK,
            TrackId::E_TRACK => Self::E_TRACK,
            TrackId::S_TRACK => Self::S_TRACK,
            TrackId::W_TRACK => Self::W_TRACK,
        }
    }
}

impl From<SidingId> for WireSidingId {
    fn from(id: SidingId) -> Self {
        match id {
            SidingId::N_SIDING => Self::N_SIDING,
            SidingId::E_SIDING => Self::E_SIDING,
            SidingId::S_SIDING => Self::S_SIDING,
            SidingId::W_SIDING => Self::W_SIDING,
        }
    }
}

impl From<BypassId> for WireBypassId {
    fn from(id: BypassId) -> Self {
        match id {
            BypassId::N_E => Self::N_E,
            BypassId::N_W => Self::N_W,
            BypassId::S_E => Self::S_E,
            BypassId::S_W => Self::S_W,
        }
    }
}

impl From<RailResource> for WireResource {
    fn from(resource: RailResource) -> Self {
        match resource {
            RailResource::Track(id) => Self::Track(id.into()),
            RailResource::Siding(id) => Self::Siding(id.into()),
            RailResource::Bypass(id) => Self::Bypass(id.into()),
            RailResource::CROSSING => Self::CROSSING,
        }
    }
}

impl From<MaybeOccupiedBy> for WireOccupied {
    fn from(occupant: MaybeOccupiedBy) -> Self {
        match occupant {
            MaybeOccupiedBy::Some(train) => Self::Some(train.into()),
            MaybeOccupiedBy::None => Self::None,
        }
    }
}

impl From<TrainState> for WireTrainState {
    fn from(state: TrainState) -> Self {
        match state {
            TrainState::IS_APPROACHING => Self::IS_APPROACHING,
            TrainState::IS_IN_SIDING(id) => Self::IS_IN_SIDING(id.into()),
            TrainState::IS_IN_BYPASS(id) => Self::IS_IN_BYPASS(id.into()),
            TrainState::IS_CROSSING => Self::IS_CROSSING,
            TrainState::IS_SPEEDING => Self::IS_SPEEDING,
        }
    }
}

use super::path::{bypass_of, path_for, path_uses_crossing, MaybeBypass, MaybePath};
use super::resource::{
    bypasses_attached_to, pair_contains, principal_track, MaybeOccupiedBy, RailResource,
};
use super::state::{Junction, Occupancy, TrainState, TrainStates};
use super::train::{own_siding, source, Destination, Train, TRAINS};

/// Quint `discard`: `all { false, keep }`. The action is not enabled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActionDisabled;

impl Junction {
    /// Quint `keep`. Every state variable stays as it is.
    fn keep(self) -> Self {
        self
    }

    /// Quint `discard`. The successor would be `keep`, and the action is disabled.
    fn discard(self) -> Result<Self, ActionDisabled> {
        let _kept = self.keep();
        Err(ActionDisabled)
    }

    /// Quint `grant`. Replaces the train state and the occupancy, and leaves
    /// `destination` unchanged.
    fn grant(self, next_state: TrainStates, next_occupancy: Occupancy) -> Self {
        Self {
            train_is_in_state: next_state,
            resource_occupancy: next_occupancy,
            destination: self.destination,
        }
    }

    /// Quint `advance(t)`. The first of the four actions that accepts `t` is the move.
    pub fn advance(self, t: Train) -> Result<Self, ActionDisabled> {
        self.choose_a_approaching_train(t)
            .or_else(|_| self.choose_a_siding_train(t))
            .or_else(|_| self.choose_a_bypassing_train(t))
            .or_else(|_| self.choose_a_crossing_train(t))
    }

    /// Quint `choose_a_approaching_train(t)`. `t` is passed in. A train that is
    /// not approaching, or whose source principal is occupied, is discarded.
    ///
    /// A train whose source is another train's destination takes its own siding.
    /// Otherwise a corner path takes its bypass. A through path enters
    /// `IS_CROSSING` and holds its source principal and `CROSSING`.
    pub fn choose_a_approaching_train(self, t: Train) -> Result<Self, ActionDisabled> {
        if !self.available_approaching(t) {
            return self.discard();
        }
        let Destination::GoingTo(dest) = self.destination.get(t) else {
            return self.discard();
        };
        let MaybePath::SomePath(p) = path_for(source(t), dest) else {
            return self.discard();
        };

        if self.another_train_going_to_its_source(t) {
            let siding = RailResource::Siding(own_siding(t));
            if self.resource_occupancy.get(siding) != MaybeOccupiedBy::None {
                return self.discard();
            }
            let mut next_state = self.train_is_in_state;
            next_state.set(t, TrainState::IS_IN_SIDING(own_siding(t)));
            let mut next_occupancy = self.resource_occupancy;
            next_occupancy.set(siding, MaybeOccupiedBy::Some(t));
            Ok(self.grant(next_state, next_occupancy))
        } else {
            match bypass_of(p) {
                MaybeBypass::SomeBypass(b) => {
                    let bypass = RailResource::Bypass(b);
                    if self.resource_occupancy.get(bypass) != MaybeOccupiedBy::None {
                        return self.discard();
                    }
                    let mut next_state = self.train_is_in_state;
                    next_state.set(t, TrainState::IS_IN_BYPASS(b));
                    let mut next_occupancy = self.resource_occupancy;
                    next_occupancy.set(bypass, MaybeOccupiedBy::Some(t));
                    Ok(self.grant(next_state, next_occupancy))
                }
                MaybeBypass::NoBypass => {
                    if self.resource_occupancy.get(RailResource::CROSSING) != MaybeOccupiedBy::None
                    {
                        return self.discard();
                    }
                    let track = RailResource::Track(principal_track(source(t)));
                    let mut next_state = self.train_is_in_state;
                    next_state.set(t, TrainState::IS_CROSSING);
                    let mut next_occupancy = self.resource_occupancy;
                    next_occupancy.set(track, MaybeOccupiedBy::Some(t));
                    next_occupancy.set(RailResource::CROSSING, MaybeOccupiedBy::Some(t));
                    Ok(self.grant(next_state, next_occupancy))
                }
            }
        }
    }

    /// Quint `choose_a_siding_train(t)`. `t` is passed in. A train that is not
    /// in a siding is discarded. A through route takes the source principal and `CROSSING`.
    /// A corner route takes the bypass attached to that principal. The siding
    /// is freed either way.
    pub fn choose_a_siding_train(self, t: Train) -> Result<Self, ActionDisabled> {
        if !self.in_siding(t) {
            return self.discard();
        }
        let origin = source(t);
        let track_id = principal_track(origin);
        let track = RailResource::Track(track_id);
        let attached = bypasses_attached_to(track_id);
        let siding = RailResource::Siding(own_siding(t));
        let Destination::GoingTo(dest) = self.destination.get(t) else {
            return self.discard();
        };
        let MaybePath::SomePath(route) = path_for(origin, dest) else {
            return self.discard();
        };

        if path_uses_crossing(route) {
            if self.resource_occupancy.get(track) != MaybeOccupiedBy::None
                || self.resource_occupancy.get(RailResource::CROSSING) != MaybeOccupiedBy::None
            {
                return self.discard();
            }
            let mut next_state = self.train_is_in_state;
            next_state.set(t, TrainState::IS_CROSSING);
            let mut next_occupancy = self.resource_occupancy;
            next_occupancy.set(siding, MaybeOccupiedBy::None);
            next_occupancy.set(track, MaybeOccupiedBy::Some(t));
            next_occupancy.set(RailResource::CROSSING, MaybeOccupiedBy::Some(t));
            Ok(self.grant(next_state, next_occupancy))
        } else {
            match bypass_of(route) {
                MaybeBypass::NoBypass => self.discard(),
                MaybeBypass::SomeBypass(b) => {
                    let bypass = RailResource::Bypass(b);
                    if pair_contains(attached, b)
                        && self.resource_occupancy.get(bypass) == MaybeOccupiedBy::None
                    {
                        let mut next_state = self.train_is_in_state;
                        next_state.set(t, TrainState::IS_IN_BYPASS(b));
                        let mut next_occupancy = self.resource_occupancy;
                        next_occupancy.set(siding, MaybeOccupiedBy::None);
                        next_occupancy.set(bypass, MaybeOccupiedBy::Some(t));
                        Ok(self.grant(next_state, next_occupancy))
                    } else {
                        self.discard()
                    }
                }
            }
        }
    }

    /// Quint `choose_a_bypassing_train(t)`. `t` is passed in. A train that is
    /// not in a bypass, or whose destination principal is occupied, is
    /// discarded. The bypass is released and the train becomes `IS_SPEEDING`.
    pub fn choose_a_bypassing_train(self, t: Train) -> Result<Self, ActionDisabled> {
        if !self.available_bypassing(t) {
            return self.discard();
        }
        let Destination::GoingTo(_) = self.destination.get(t) else {
            return self.discard();
        };
        match self.train_is_in_state.get(t) {
            TrainState::IS_IN_BYPASS(b) => {
                let mut next_state = self.train_is_in_state;
                next_state.set(t, TrainState::IS_SPEEDING);
                let mut next_occupancy = self.resource_occupancy;
                next_occupancy.set(RailResource::Bypass(b), MaybeOccupiedBy::None);
                Ok(self.grant(next_state, next_occupancy))
            }
            _ => self.discard(),
        }
    }

    /// Quint `choose_a_crossing_train(t)`. `t` is passed in. A train that is
    /// not in `CROSSING` is discarded. The source principal and `CROSSING` are
    /// released and the train becomes `IS_SPEEDING`.
    pub fn choose_a_crossing_train(self, t: Train) -> Result<Self, ActionDisabled> {
        if !self.in_crossing(t) {
            return self.discard();
        }
        let track = RailResource::Track(principal_track(source(t)));
        let mut next_state = self.train_is_in_state;
        next_state.set(t, TrainState::IS_SPEEDING);
        let mut next_occupancy = self.resource_occupancy;
        next_occupancy.set(track, MaybeOccupiedBy::None);
        next_occupancy.set(RailResource::CROSSING, MaybeOccupiedBy::None);
        Ok(self.grant(next_state, next_occupancy))
    }

    /// Approaching trains whose source principal is free. The Quint action
    /// discards `t` when this is false.
    fn available_approaching(self, t: Train) -> bool {
        matches!(self.train_is_in_state.get(t), TrainState::IS_APPROACHING)
            && self
                .resource_occupancy
                .get(RailResource::Track(principal_track(source(t))))
                == MaybeOccupiedBy::None
    }

    fn in_siding(self, t: Train) -> bool {
        matches!(self.train_is_in_state.get(t), TrainState::IS_IN_SIDING(_))
    }

    fn in_crossing(self, t: Train) -> bool {
        matches!(self.train_is_in_state.get(t), TrainState::IS_CROSSING)
    }

    /// Bypassing trains whose destination principal is free.
    fn available_bypassing(self, t: Train) -> bool {
        matches!(self.train_is_in_state.get(t), TrainState::IS_IN_BYPASS(_))
            && self.destination_track_is_free(t)
    }

    /// A declared destination whose principal is free. `UNDECLARED` is not free.
    fn destination_track_is_free(self, t: Train) -> bool {
        match self.destination.get(t) {
            Destination::GoingTo(dest) => {
                self.resource_occupancy
                    .get(RailResource::Track(principal_track(dest)))
                    == MaybeOccupiedBy::None
            }
            Destination::UNDECLARED => false,
        }
    }

    /// Some other train has declared `source(t)` as its destination.
    fn another_train_going_to_its_source(self, t: Train) -> bool {
        TRAINS.iter().any(|&other| {
            other != t
                && matches!(
                    self.destination.get(other),
                    Destination::GoingTo(d) if d == source(t)
                )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::junction_participants::direction::Direction;
    use crate::junction_participants::resource::{BypassId, SidingId, TrackId};
    use crate::junction_participants::state::Destinations;
    use crate::junction_participants::train::Destination;

    fn going(n: Direction, s: Direction, e: Direction, w: Direction) -> Junction {
        Junction::initial(Destinations {
            train_n: Destination::GoingTo(n),
            train_s: Destination::GoingTo(s),
            train_e: Destination::GoingTo(e),
            train_w: Destination::GoingTo(w),
        })
        .expect("legal destinations")
    }

    fn siding_case() -> Junction {
        going(Direction::E, Direction::N, Direction::W, Direction::S)
    }

    fn bypass_case() -> Junction {
        going(Direction::E, Direction::E, Direction::W, Direction::S)
    }

    fn through_case() -> Junction {
        going(Direction::S, Direction::E, Direction::W, Direction::S)
    }

    fn occupied_by(junction: &mut Junction, resource: RailResource, train: Train) {
        junction
            .resource_occupancy
            .set(resource, MaybeOccupiedBy::Some(train));
    }

    fn put_in_own_siding(junction: &mut Junction, t: Train) {
        let siding = own_siding(t);
        junction
            .train_is_in_state
            .set(t, TrainState::IS_IN_SIDING(siding));
        junction
            .resource_occupancy
            .set(RailResource::Siding(siding), MaybeOccupiedBy::Some(t));
    }

    fn refused(junction: Junction, step: Result<Junction, ActionDisabled>) {
        assert_eq!(step, Err(ActionDisabled));
        let _unchanged = junction;
    }

    #[test]
    fn siding_when_another_train_is_coming_to_the_source() {
        let junction = siding_case();
        let next = junction
            .choose_a_approaching_train(Train::TrainN)
            .expect("siding is free");
        assert_eq!(next.destination, junction.destination);
        assert_eq!(
            next.train_is_in_state.get(Train::TrainN),
            TrainState::IS_IN_SIDING(SidingId::N_SIDING)
        );
        let mut occupancy = Occupancy::INITIAL;
        occupancy.set(
            RailResource::Siding(SidingId::N_SIDING),
            MaybeOccupiedBy::Some(Train::TrainN),
        );
        assert_eq!(next.resource_occupancy, occupancy);
    }

    #[test]
    fn corner_path_takes_the_bypass() {
        let junction = bypass_case();
        let next = junction
            .choose_a_approaching_train(Train::TrainN)
            .expect("bypass is free");
        assert_eq!(next.destination, junction.destination);
        assert_eq!(
            next.train_is_in_state.get(Train::TrainN),
            TrainState::IS_IN_BYPASS(BypassId::N_E)
        );
        let mut occupancy = Occupancy::INITIAL;
        occupancy.set(
            RailResource::Bypass(BypassId::N_E),
            MaybeOccupiedBy::Some(Train::TrainN),
        );
        assert_eq!(next.resource_occupancy, occupancy);
    }

    #[test]
    fn through_path_enters_crossing_and_holds_it() {
        let junction = through_case();
        let next = junction
            .choose_a_approaching_train(Train::TrainN)
            .expect("crossing is free");
        assert_eq!(next.destination, junction.destination);
        assert_eq!(
            next.train_is_in_state.get(Train::TrainN),
            TrainState::IS_CROSSING
        );
        assert_eq!(
            next.resource_occupancy
                .get(RailResource::Track(TrackId::N_TRACK)),
            MaybeOccupiedBy::Some(Train::TrainN)
        );
        assert_eq!(
            next.resource_occupancy.get(RailResource::CROSSING),
            MaybeOccupiedBy::Some(Train::TrainN)
        );
    }

    #[test]
    fn a_second_through_train_waits_until_the_crossing_is_released() {
        let junction = going(Direction::W, Direction::N, Direction::W, Direction::N);
        let held = junction
            .choose_a_approaching_train(Train::TrainS)
            .expect("crossing is free");
        refused(held, held.choose_a_approaching_train(Train::TrainE));
        let released = held
            .choose_a_crossing_train(Train::TrainS)
            .expect("S is on the crossing");
        assert_eq!(
            released.train_is_in_state.get(Train::TrainS),
            TrainState::IS_SPEEDING
        );
        assert_eq!(
            released.resource_occupancy.get(RailResource::CROSSING),
            MaybeOccupiedBy::None
        );
        let next = released
            .choose_a_approaching_train(Train::TrainE)
            .expect("crossing is free again");
        assert_eq!(
            next.train_is_in_state.get(Train::TrainE),
            TrainState::IS_CROSSING
        );
        assert_eq!(
            next.resource_occupancy.get(RailResource::CROSSING),
            MaybeOccupiedBy::Some(Train::TrainE)
        );
    }

    #[test]
    fn invariants_hold_while_one_through_train_occupies_the_crossing() {
        let start = going(Direction::W, Direction::N, Direction::W, Direction::N);
        assert!(start.coordination_invariant());
        let held = start
            .choose_a_approaching_train(Train::TrainS)
            .expect("crossing is free");
        assert!(held.coordination_invariant());
        assert_eq!(
            held.train_is_in_state.get(Train::TrainS),
            TrainState::IS_CROSSING
        );
        assert_eq!(
            held.resource_occupancy.get(RailResource::CROSSING),
            MaybeOccupiedBy::Some(Train::TrainS)
        );
        let waiting = held.choose_a_approaching_train(Train::TrainE);
        assert!(waiting.is_err());
        assert!(held.coordination_invariant());
        let released = held
            .choose_a_crossing_train(Train::TrainS)
            .expect("S leaves the crossing");
        assert!(released.coordination_invariant());
        assert_eq!(
            released.resource_occupancy.get(RailResource::CROSSING),
            MaybeOccupiedBy::None
        );
        let next = released
            .choose_a_approaching_train(Train::TrainE)
            .expect("crossing is free again");
        assert!(next.coordination_invariant());
        assert_eq!(
            next.train_is_in_state.get(Train::TrainE),
            TrainState::IS_CROSSING
        );
        assert_eq!(
            next.resource_occupancy.get(RailResource::CROSSING),
            MaybeOccupiedBy::Some(Train::TrainE)
        );
    }

    #[test]
    fn a_train_that_is_not_approaching_is_discarded() {
        let mut junction = bypass_case();
        junction
            .train_is_in_state
            .set(Train::TrainN, TrainState::IS_SPEEDING);
        refused(junction, junction.choose_a_approaching_train(Train::TrainN));
    }

    #[test]
    fn an_occupied_source_principal_discards_the_train() {
        let mut junction = bypass_case();
        occupied_by(
            &mut junction,
            RailResource::Track(TrackId::N_TRACK),
            Train::TrainS,
        );
        refused(junction, junction.choose_a_approaching_train(Train::TrainN));
    }

    #[test]
    fn an_occupied_siding_discards_the_train() {
        let mut junction = siding_case();
        occupied_by(
            &mut junction,
            RailResource::Siding(SidingId::N_SIDING),
            Train::TrainS,
        );
        refused(junction, junction.choose_a_approaching_train(Train::TrainN));
    }

    #[test]
    fn an_occupied_bypass_discards_the_train() {
        let mut junction = bypass_case();
        occupied_by(
            &mut junction,
            RailResource::Bypass(BypassId::N_E),
            Train::TrainE,
        );
        refused(junction, junction.choose_a_approaching_train(Train::TrainN));
    }

    #[test]
    fn an_occupied_crossing_discards_a_through_train() {
        let mut junction = through_case();
        occupied_by(&mut junction, RailResource::CROSSING, Train::TrainE);
        refused(junction, junction.choose_a_approaching_train(Train::TrainN));
    }

    #[test]
    fn leaving_a_siding_on_a_through_route_enters_crossing() {
        let mut junction = through_case();
        put_in_own_siding(&mut junction, Train::TrainN);
        let next = junction
            .choose_a_siding_train(Train::TrainN)
            .expect("principal and crossing are free");
        assert_eq!(next.destination, junction.destination);
        assert_eq!(
            next.train_is_in_state.get(Train::TrainN),
            TrainState::IS_CROSSING
        );
        assert_eq!(
            next.resource_occupancy
                .get(RailResource::Siding(SidingId::N_SIDING)),
            MaybeOccupiedBy::None
        );
        assert_eq!(
            next.resource_occupancy
                .get(RailResource::Track(TrackId::N_TRACK)),
            MaybeOccupiedBy::Some(Train::TrainN)
        );
        assert_eq!(
            next.resource_occupancy.get(RailResource::CROSSING),
            MaybeOccupiedBy::Some(Train::TrainN)
        );
    }

    #[test]
    fn leaving_a_siding_on_a_corner_route_takes_the_bypass() {
        let mut junction = bypass_case();
        put_in_own_siding(&mut junction, Train::TrainN);
        let next = junction
            .choose_a_siding_train(Train::TrainN)
            .expect("bypass is free");
        assert_eq!(next.destination, junction.destination);
        assert_eq!(
            next.train_is_in_state.get(Train::TrainN),
            TrainState::IS_IN_BYPASS(BypassId::N_E)
        );
        assert_eq!(
            next.resource_occupancy
                .get(RailResource::Siding(SidingId::N_SIDING)),
            MaybeOccupiedBy::None
        );
        assert_eq!(
            next.resource_occupancy
                .get(RailResource::Bypass(BypassId::N_E)),
            MaybeOccupiedBy::Some(Train::TrainN)
        );
        assert_eq!(
            next.resource_occupancy
                .get(RailResource::Track(TrackId::N_TRACK)),
            MaybeOccupiedBy::None
        );
    }

    #[test]
    fn a_train_outside_a_siding_is_discarded() {
        let junction = through_case();
        refused(junction, junction.choose_a_siding_train(Train::TrainN));
    }

    #[test]
    fn an_occupied_principal_blocks_leaving_the_siding() {
        let mut junction = through_case();
        put_in_own_siding(&mut junction, Train::TrainN);
        occupied_by(
            &mut junction,
            RailResource::Track(TrackId::N_TRACK),
            Train::TrainS,
        );
        refused(junction, junction.choose_a_siding_train(Train::TrainN));
    }

    #[test]
    fn a_bypassing_train_speeds_when_the_destination_principal_is_free() {
        let mut junction = bypass_case();
        junction
            .train_is_in_state
            .set(Train::TrainN, TrainState::IS_IN_BYPASS(BypassId::N_E));
        occupied_by(
            &mut junction,
            RailResource::Bypass(BypassId::N_E),
            Train::TrainN,
        );
        let next = junction
            .choose_a_bypassing_train(Train::TrainN)
            .expect("destination principal is free");
        assert_eq!(next.destination, junction.destination);
        assert_eq!(
            next.train_is_in_state.get(Train::TrainN),
            TrainState::IS_SPEEDING
        );
        assert_eq!(next.resource_occupancy, Occupancy::INITIAL);
    }

    #[test]
    fn an_occupied_destination_principal_discards_a_bypassing_train() {
        let mut junction = bypass_case();
        junction
            .train_is_in_state
            .set(Train::TrainN, TrainState::IS_IN_BYPASS(BypassId::N_E));
        occupied_by(
            &mut junction,
            RailResource::Track(TrackId::E_TRACK),
            Train::TrainE,
        );
        refused(junction, junction.choose_a_bypassing_train(Train::TrainN));
    }

    #[test]
    fn a_crossing_train_releases_its_principal_and_crossing() {
        let mut junction = through_case();
        junction
            .train_is_in_state
            .set(Train::TrainN, TrainState::IS_CROSSING);
        occupied_by(
            &mut junction,
            RailResource::Track(TrackId::N_TRACK),
            Train::TrainN,
        );
        occupied_by(&mut junction, RailResource::CROSSING, Train::TrainN);
        let next = junction
            .choose_a_crossing_train(Train::TrainN)
            .expect("train is crossing");
        assert_eq!(next.destination, junction.destination);
        assert_eq!(
            next.train_is_in_state.get(Train::TrainN),
            TrainState::IS_SPEEDING
        );
        assert_eq!(next.resource_occupancy, Occupancy::INITIAL);
    }

    #[test]
    fn a_train_outside_crossing_is_discarded() {
        let junction = through_case();
        refused(junction, junction.choose_a_crossing_train(Train::TrainN));
    }
}

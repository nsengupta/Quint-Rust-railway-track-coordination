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

// Opposite paths use the two principals and CROSSING. Adjacent paths use the
// two principals and the joining bypass. A destination chosen at init stays
// for the passage.

module TrainJunction {

  type Direction = N | E | S | W
  type Train = TrainN | TrainS | TrainE | TrainW

  // init does not produce UNDECLARED.
  type Destination = UNDECLARED | GoingTo(Direction)

  pure val trains: Set[Train] = Set(TrainN, TrainS, TrainE, TrainW)
  pure val directions: Set[Direction] = Set(N, E, S, W)

  pure def source(t: Train): Direction =
    match t {
      | TrainN => N
      | TrainE => E
      | TrainS => S
      | TrainW => W
    }

  pure def legal_destinations(t: Train): Set[Direction] =
    directions.exclude(Set(source(t)))

  pure def destination_is_legal(t: Train, d: Direction): bool =
    legal_destinations(t).contains(d)

  type TrackID = N_TRACK | E_TRACK | S_TRACK | W_TRACK
  type SidingID = N_SIDING | E_SIDING | S_SIDING | W_SIDING
  // N_E is one resource, shared by N→E and E→N.
  type BypassID = N_E | N_W | S_E | S_W

  type RailResources =
    | Track(TrackID)
    | Siding(SidingID)
    | Bypass(BypassID)
    | CROSSING

  type MaybeOccupiedBy = Some(Train) | None

  type Path = { from: Direction, to: Direction }
  type MaybePath = SomePath(Path) | NoPath
  type MaybeBypass = SomeBypass(BypassID) | NoBypass

  pure def path(origin: Direction, dest: Direction): Path = { from: origin, to: dest }

  pure def opposite(d: Direction): Direction =
    match d {
      | N => S
      | S => N
      | E => W
      | W => E
    }

  pure def bypass_between(a: Direction, b: Direction): MaybeBypass =
    match a {
      | N =>
          match b {
            | E => SomeBypass(N_E)
            | W => SomeBypass(N_W)
            | _ => NoBypass
          }
      | S =>
          match b {
            | E => SomeBypass(S_E)
            | W => SomeBypass(S_W)
            | _ => NoBypass
          }
      | E =>
          match b {
            | N => SomeBypass(N_E)
            | S => SomeBypass(S_E)
            | _ => NoBypass
          }
      | W =>
          match b {
            | N => SomeBypass(N_W)
            | S => SomeBypass(S_W)
            | _ => NoBypass
          }
    }

  pure def path_uses_crossing(p: Path): bool = p.to == opposite(p.from)

  pure def bypass_of(p: Path): MaybeBypass =
    if (path_uses_crossing(p)) NoBypass else bypass_between(p.from, p.to)

  pure def resources_of(p: Path): Set[RailResources] =
    val ends = Set(Track(principal_track(p.from)), Track(principal_track(p.to)))
    if (path_uses_crossing(p))
      ends.union(Set(CROSSING))
    else
      match bypass_of(p) {
        | SomeBypass(b) => ends.union(Set(Bypass(b)))
        | NoBypass => ends
      }

  pure def paths_contend(p: Path, q: Path): bool =
    resources_of(p).intersect(resources_of(q)).size() > 0

  pure def principal_track(d: Direction): TrackID =
    match d {
      | N => N_TRACK
      | E => E_TRACK
      | S => S_TRACK
      | W => W_TRACK
    }

  type BypassPair = { first: BypassID, second: BypassID }

  pure def bypasses_attached_to(track: TrackID): BypassPair =
    match track {
      | N_TRACK => { first: N_E, second: N_W }
      | E_TRACK => { first: N_E, second: S_E }
      | S_TRACK => { first: S_E, second: S_W }
      | W_TRACK => { first: N_W, second: S_W }
    }

  pure def pair_contains(pair: BypassPair, b: BypassID): bool =
    (b == pair.first) or (b == pair.second)

  // Held only while the train is IS_IN_SIDING. A path does not include it.
  pure def own_siding(t: Train): SidingID =
    match t {
      | TrainN => N_SIDING
      | TrainE => E_SIDING
      | TrainS => S_SIDING
      | TrainW => W_SIDING
    }

  pure def path_for(origin: Direction, dest: Direction): MaybePath =
    if (origin == dest) NoPath else SomePath(path(origin, dest))

  pure val all_paths: Set[Path] =
    directions.fold(Set(), (acc, origin) =>
      acc.union(directions.exclude(Set(origin)).map(dest => path(origin, dest)))
    )

  pure val every_legal_mission_has_a_path =
    trains.forall(t =>
      legal_destinations(t).forall(d =>
        match path_for(source(t), d) {
          | SomePath(_) => true
          | NoPath => false
        }
      )
    )

  pure val through_paths_share_only_crossing =
    resources_of(path(N, S)).intersect(resources_of(path(E, W))) == Set(CROSSING)

  pure val corner_paths_share_a_principal =
    paths_contend(path(N, E), path(S, E))
    and not(path_uses_crossing(path(N, E)))
    and not(path_uses_crossing(path(S, E)))

  pure val sidings_are_outside_every_path =
    all_paths.forall(p =>
      resources_of(p).forall(r =>
        match r {
          | Siding(_) => false
          | _ => true
        }
      )
    )

  pure val every_bypass_joins_two_directions =
    Set(N_E, N_W, S_E, S_W).forall(b =>
      all_paths.filter(p => resources_of(p).contains(Bypass(b))).size() == 2
    )

  type TrainState =
    | IS_APPROACHING
    | IS_IN_SIDING(SidingID)
    | IS_IN_BYPASS(BypassID)
    | IS_CROSSING
    | IS_SPEEDING

  pure val initialTrainState = Map(
      TrainN -> IS_APPROACHING,
      TrainS -> IS_APPROACHING,
      TrainE -> IS_APPROACHING,
      TrainW -> IS_APPROACHING
  )

  pure val initialOccupancy: RailResources -> MaybeOccupiedBy = Map(
      Track(N_TRACK) -> None,
      Track(E_TRACK) -> None,
      Track(S_TRACK) -> None,
      Track(W_TRACK) -> None,
      Bypass(N_E) -> None,
      Bypass(N_W) -> None,
      Bypass(S_E) -> None,
      Bypass(S_W) -> None,
      Siding(N_SIDING) -> None,
      Siding(E_SIDING) -> None,
      Siding(S_SIDING) -> None,
      Siding(W_SIDING) -> None,
      CROSSING -> None
  )

  var train_is_in_state: Train -> TrainState
  var resource_occupancy: RailResources -> MaybeOccupiedBy
  var destination: Train -> Destination

  // The path is derived from the destination.
  def chosen_path(t: Train): MaybePath =
    match destination.get(t) {
      | UNDECLARED => NoPath
      | GoingTo(d) => path_for(source(t), d)
    }

  def trains_contend(a: Train, b: Train): bool =
    match chosen_path(a) {
      | SomePath(pa) =>
          match chosen_path(b) {
            | SomePath(pb) => paths_contend(pa, pb)
            | NoPath => false
          }
      | NoPath => false
    }

  val approaching_trains: Set[Train] = trains.filter(t =>
    match train_is_in_state.get(t) {
      | IS_APPROACHING => true
      | _ => false
    }
  )

  val siding_trains: Set[Train] = trains.filter(t =>
    match train_is_in_state.get(t) {
      | IS_IN_SIDING(_) => true
      | _ => false
    }
  )

  val bypassing_trains: Set[Train] = trains.filter(t =>
    match train_is_in_state.get(t) {
      | IS_IN_BYPASS(_) => true
      | _ => false
    }
  )

  val crossing_trains: Set[Train] = trains.filter(t =>
    match train_is_in_state.get(t) {
      | IS_CROSSING => true
      | _ => false
    }
  )

  val speeding_trains: Set[Train] = trains.filter(t =>
    match train_is_in_state.get(t) {
      | IS_SPEEDING => true
      | _ => false
    }
  )

  // Crossing is not waiting: that train already holds CROSSING.
  val waiting_trains: Set[Train] =
    approaching_trains.union(siding_trains).union(bypassing_trains)

  def all_trains_are_speeding: bool = speeding_trains == trains

  def all_resources_are_free: bool =
    resource_occupancy.keys().forall(k => resource_occupancy.get(k) == None)

  def resources_held_by(t: Train): Set[RailResources] =
    resource_occupancy.keys().filter(k => resource_occupancy.get(k) == Some(t))

  // A train holds only its path resources, plus its own siding while IS_IN_SIDING.
  def trains_occupy_only_their_routes: bool =
    trains.forall(t =>
      match chosen_path(t) {
        | NoPath => resources_held_by(t).size() == 0
        | SomePath(p) =>
            resources_held_by(t).subseteq(
              match train_is_in_state.get(t) {
                | IS_IN_SIDING(_) => resources_of(p).union(Set(Siding(own_siding(t))))
                | _ => resources_of(p)
              }
            )
            and (path_uses_crossing(p) or (resource_occupancy.get(CROSSING) != Some(t)))
      }
    )

  def sidings_are_each_trains_own: bool =
    trains.forall(t =>
      match train_is_in_state.get(t) {
        | IS_IN_SIDING(s) => s == own_siding(t)
        | _ => true
      }
    )

  def crossing_train_holds_principal_and_crossing: bool =
    trains.forall(t =>
      match train_is_in_state.get(t) {
        | IS_CROSSING =>
            (resource_occupancy.get(Track(principal_track(source(t)))) == Some(t))
            and (resource_occupancy.get(CROSSING) == Some(t))
        | _ => true
      }
    )

  def speeding_train_holds_nothing: bool =
    trains.forall(t =>
      match train_is_in_state.get(t) {
        | IS_SPEEDING => resources_held_by(t).size() == 0
        | _ => true
      }
    )

  // Safety only. Trains may still be inside the junction.
  def coordination_invariant: bool =
    trains_occupy_only_their_routes
    and sidings_are_each_trains_own
    and crossing_train_holds_principal_and_crossing
    and speeding_train_holds_nothing

  // Weak fairness of advance(t): a train that stays enabled is eventually moved.
  temporal eventually_all_trains_are_speeding =
    trains.forall(t =>
      advance(t).weakFair((train_is_in_state, resource_occupancy, destination))
    ) implies eventually(all_trains_are_speeding)

  def another_train_going_to_its_source(t: Train): bool =
    trains.exists(other =>
      (other != t) and
      match destination.get(other) {
        | GoingTo(d) => d == source(t)
        | UNDECLARED => false
      }
    )

  action init = all {
    nondet destN = oneOf(legal_destinations(TrainN))
    nondet destS = oneOf(legal_destinations(TrainS))
    nondet destE = oneOf(legal_destinations(TrainE))
    nondet destW = oneOf(legal_destinations(TrainW))
    all {
      resource_occupancy' = initialOccupancy,
      train_is_in_state'  = initialTrainState,
      destination' = Map(
        TrainN -> GoingTo(destN),
        TrainS -> GoingTo(destS),
        TrainE -> GoingTo(destE),
        TrainW -> GoingTo(destW)
      ),
    }
  }

action advance(t: Train): bool = any {
  choose_a_approaching_train(t),
  choose_a_siding_train(t),
  choose_a_bypassing_train(t),
  choose_a_crossing_train(t),
}

action choose_a_train = all {
  nondet t = oneOf(trains)
  advance(t)
}

  // discard assigns every state variable so the successor is complete.
  action keep = all {
    train_is_in_state' = train_is_in_state,
    resource_occupancy' = resource_occupancy,
    destination' = destination,
  }

  action discard = all { false, keep }

  action grant(nextState: Train -> TrainState, nextOccupancy: RailResources -> MaybeOccupiedBy): bool =
      all {
        train_is_in_state' = nextState,
        resource_occupancy' = nextOccupancy,
        destination' = destination,
     }

  // If another train is going to t's source, t takes its own siding.
  // Otherwise a through path enters IS_CROSSING and holds CROSSING.
  action choose_a_approaching_train(t: Train): bool = all {
    val origin = source(t)
    val eligible =
      approaching_trains.contains(t)
      and (resource_occupancy.get(Track(principal_track(origin))) == None)
    if (not(eligible))
      discard
    else
    match destination.get(t) {
      | UNDECLARED => discard
      | GoingTo(dest) =>
          match path_for(origin, dest) {
            | NoPath => discard
            | SomePath(p) =>
                if (another_train_going_to_its_source(t))
                  all {
                    resource_occupancy.get(Siding(own_siding(t))) == None,
                    grant(
                      train_is_in_state.set(t, IS_IN_SIDING(own_siding(t))),
                      resource_occupancy.set(Siding(own_siding(t)), Some(t))
                    ),
                  }
                else
                  match bypass_of(p) {
                    | SomeBypass(b) =>
                        all {
                          resource_occupancy.get(Bypass(b)) == None,
                          grant(
                            train_is_in_state.set(t, IS_IN_BYPASS(b)),
                            resource_occupancy.set(Bypass(b), Some(t))
                          ),
                        }
                    | NoBypass =>
                        all {
                          resource_occupancy.get(CROSSING) == None,
                          grant(
                            train_is_in_state.set(t, IS_CROSSING),
                            resource_occupancy
                              .set(Track(principal_track(origin)), Some(t))
                              .set(CROSSING, Some(t))
                          ),
                        }
                  }
          }
    }
  }

  action choose_a_siding_train(t: Train): bool = all {
    val origin = source(t)
    if (not(siding_trains.contains(t)))
      discard
    else
    val trackId = principal_track(origin)
    val track = Track(trackId)
    val attached = bypasses_attached_to(trackId)
    val siding = Siding(own_siding(t))
    match destination.get(t) {
      | UNDECLARED => discard
      | GoingTo(dest) =>
          match path_for(origin, dest) {
            | NoPath => discard
            | SomePath(route) =>
                if (path_uses_crossing(route))
                  all {
                    resource_occupancy.get(track) == None,
                    resource_occupancy.get(CROSSING) == None,
                    grant(
                      train_is_in_state.set(t, IS_CROSSING),
                      resource_occupancy.set(siding, None).set(track, Some(t)).set(CROSSING, Some(t))
                    ),
                  }
                else
                  match bypass_of(route) {
                    | NoBypass => discard
                    | SomeBypass(b) =>
                        if (pair_contains(attached, b) and (resource_occupancy.get(Bypass(b)) == None))
                          grant(
                            train_is_in_state.set(t, IS_IN_BYPASS(b)),
                            resource_occupancy.set(siding, None).set(Bypass(b), Some(t))
                          )
                        else
                          discard
                  }
          }
    }
  }

  def destination_track_is_free(t: Train): bool =
    match destination.get(t) {
      | GoingTo(dest) => resource_occupancy.get(Track(principal_track(dest))) == None
      | UNDECLARED => false
    }

  action choose_a_bypassing_train(t: Train): bool = all {
    if (not(bypassing_trains.contains(t)) or not(destination_track_is_free(t)))
      discard
    else
    match destination.get(t) {
      | UNDECLARED => discard
      | GoingTo(_) =>
          match train_is_in_state.get(t) {
            | IS_IN_BYPASS(b) =>
                grant(
                  train_is_in_state.set(t, IS_SPEEDING),
                  resource_occupancy.set(Bypass(b), None)
                )
            | _ => discard
          }
    }
  }

  // SPEEDING releases the source principal and CROSSING.
  action choose_a_crossing_train(t: Train): bool = all {
    val track = Track(principal_track(source(t)))
    if (not(crossing_trains.contains(t)))
      discard
    else
      grant(
        train_is_in_state.set(t, IS_SPEEDING),
        resource_occupancy.set(track, None).set(CROSSING, None)
      )
  }

  action step = choose_a_train

  run check_paths = all {
    assert(resources_of(path(N, S)) == Set(Track(N_TRACK), CROSSING, Track(S_TRACK))),
    assert(resources_of(path(N, E)) == Set(Track(N_TRACK), Bypass(N_E), Track(E_TRACK))),
    assert(path_for(N, S) == SomePath(path(N, S))),
    assert(path_for(S, N) == SomePath(path(S, N))),
    assert(path_for(N, E) == SomePath(path(N, E))),
    assert(path_for(E, N) == SomePath(path(E, N))),
    assert(path_for(N, N) == NoPath),
    assert(legal_destinations(TrainN) == Set(S, E, W)),
    assert(every_legal_mission_has_a_path),
    assert(through_paths_share_only_crossing),
    assert(corner_paths_share_a_principal),
    assert(sidings_are_outside_every_path),
    assert(every_bypass_joins_two_directions),
    assert(paths_contend(path(N, S), path(E, W))),
    assert(not(paths_contend(path(N, E), path(S, W)))),
  }

  run check_init_chooses_a_legal_destination =
    init.then(all {
      assert(trains.forall(t =>
        match destination.get(t) {
          | GoingTo(d) => destination_is_legal(t, d)
          | UNDECLARED => false
        }
      )),
      assert(trains.forall(t =>
        match chosen_path(t) {
          | SomePath(_) => true
          | NoPath => false
        }
      )),
      assert(approaching_trains == trains),
      assert(waiting_trains == trains),
      assert(siding_trains == Set()),
      assert(bypassing_trains == Set()),
      assert(speeding_trains == Set()),
      keep,
    })

}

// A path is a directed pair of primary directions, such as N → E or S → N.
// An approaching train carries that pair and nothing else: the siding, the
// bypass, and CROSSING are granted later by a coordination step.
//
// init chooses each destination, one of the other three directions. The trains
// are already IS_APPROACHING; every resource starts free.
//
// The resources of a path are derived from the pair. Opposite directions use
// the two principals and CROSSING. Adjacent directions use the two principals
// and the one bypass that joins them. Two trains contend when those derived
// sets intersect. N → S and E → W meet at CROSSING. N → E and S → E meet at
// the east principal.

module SingleTrackTrainJunction {

  //-----------------------------------------------------------------------
  // Trains are the four approaches. A destination is a compass direction.
  //-----------------------------------------------------------------------

  type Direction = N | E | S | W
  type Train = TrainN | TrainS | TrainE | TrainW

  // init stores GoingTo(d), with d drawn from legal_destinations(t).
  // That choice stays for the passage. init does not produce UNDECLARED.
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

  // (TrainN, N) is not a mission. The other three directions are.
  pure def legal_destinations(t: Train): Set[Direction] =
    directions.exclude(Set(source(t)))

  pure def destination_is_legal(t: Train, d: Direction): bool =
    legal_destinations(t).contains(d)

  //-----------------------------------------------------------------------
  // Exclusive resources. Bypasses are in this set. Each bypass is one
  // bidirectional track. Each siding admits only the train of that approach.
  //-----------------------------------------------------------------------


  type TrackID = N_TRACK | E_TRACK | S_TRACK | W_TRACK
  type SidingID = N_SIDING | E_SIDING | S_SIDING | W_SIDING
  // One id per physical bypass. N_E is the same resource for TrainN→E and TrainE→N.
  type BypassID = N_E | N_W | S_E | S_W

  type RailResources =
    | Track(TrackID)
    | Siding(SidingID)
    | Bypass(BypassID)
    | CROSSING

  type MaybeOccupiedBy = Some(Train) | None

  //-----------------------------------------------------------------------
  // A path is the directed pair from → to. N → E and E → N are different
  // paths. They share the physical bypass N_E; that id is not part of the path.
  //-----------------------------------------------------------------------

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

  // The physical bypass joining two adjacent directions. Opposite directions
  // and a direction with itself have none.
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

  // Opposite paths use CROSSING. Adjacent paths use the one joining bypass.
  // Sidings are never included.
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

  // Derived by intersecting the resources of the two paths.
  pure def paths_contend(p: Path, q: Path): bool =
    resources_of(p).intersect(resources_of(q)).size() > 0

  pure def principal_track(d: Direction): TrackID =
    match d {
      | N => N_TRACK
      | E => E_TRACK
      | S => S_TRACK
      | W => W_TRACK
    }

  // The two bypasses that meet a principal track.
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

  // A path does not contain a siding. This names the siding a coordination step
  // may grant. While the train is IS_IN_SIDING, that siding is held in addition
  // to resources_of(path).
  pure def own_siding(t: Train): SidingID =
    match t {
      | TrainN => N_SIDING
      | TrainE => E_SIDING
      | TrainS => S_SIDING
      | TrainW => W_SIDING
    }

  // from == to is not a path. Every other pair is the path itself.
  pure def path_for(origin: Direction, dest: Direction): MaybePath =
    if (origin == dest) NoPath else SomePath(path(origin, dest))

  // The twelve directed paths: four origins, each with the other three destinations.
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

  // N → S and E → W meet at CROSSING and nowhere else.
  pure val through_paths_share_only_crossing =
    resources_of(path(N, S)).intersect(resources_of(path(E, W))) == Set(CROSSING)

  // N → E and S → E meet at the east principal. Neither path uses CROSSING.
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

  // Each physical bypass is the connector of one unordered pair, so exactly
  // two directed paths use it: N → E and E → N both use N_E.
  pure val every_bypass_joins_two_directions =
    Set(N_E, N_W, S_E, S_W).forall(b =>
      all_paths.filter(p => resources_of(p).contains(Bypass(b))).size() == 2
    )

  //-----------------------------------------------------------------------
  // State. The path is derived from the destination, so the two cannot drift.
  //-----------------------------------------------------------------------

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

  // Reads destination. NoPath only for UNDECLARED, which init does not produce.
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

  // Trains in each condition. These read train_is_in_state.
  // waiting_trains is the protocol's WAITING condition: still at the approach,
  // held in its siding, or held on a bypass. SPEEDING has left the area.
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

  val waiting_trains: Set[Train] =
    approaching_trains.union(siding_trains).union(bypassing_trains)

  // Every train has left the coordination area, and nothing is still held.
  def all_trains_are_speeding: bool = speeding_trains == trains

  def all_resources_are_free: bool =
    resource_occupancy.keys().forall(k => resource_occupancy.get(k) == None)

  // Resources this train is recorded as holding.
  def resources_held_by(t: Train): Set[RailResources] =
    resource_occupancy.keys().filter(k => resource_occupancy.get(k) == Some(t))

  // The route check against the current state. Every train holds only resources
  // in resources_of(chosen_path(t)), plus its own siding while it is in that
  // siding. A path that does not contain CROSSING therefore cannot have that
  // train as the occupant of CROSSING. An undeclared train holds nothing.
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

  // A train recorded in a siding is in its own siding. Other states are outside this rule.
  def sidings_are_each_trains_own: bool =
    trains.forall(t =>
      match train_is_in_state.get(t) {
        | IS_IN_SIDING(s) => s == own_siding(t)
        | _ => true
      }
    )

  // A train in CROSSING holds its own principal and CROSSING.
  def crossing_train_holds_principal_and_crossing: bool =
    trains.forall(t =>
      match train_is_in_state.get(t) {
        | IS_CROSSING =>
            (resource_occupancy.get(Track(principal_track(source(t)))) == Some(t))
            and (resource_occupancy.get(CROSSING) == Some(t))
        | _ => true
      }
    )

  // A train that is SPEEDING holds no resource.
  def speeding_train_holds_nothing: bool =
    trains.forall(t =>
      match train_is_in_state.get(t) {
        | IS_SPEEDING => resources_held_by(t).size() == 0
        | _ => true
      }
    )

  // Every settled safety check. The terminal goal is not included: a state may
  // satisfy this while trains are still inside the junction.
  def coordination_invariant: bool =
    trains_occupy_only_their_routes
    and sidings_are_each_trains_own
    and crossing_train_holds_principal_and_crossing
    and speeding_train_holds_nothing

  // Every fair run reaches a state in which every train is SPEEDING.
  // Strong fairness of advance(t): if that train is enabled infinitely often,
  // it moves infinitely often. With four trains, this also rules out a run
  // that stutters while some train stays able to move.
  temporal eventually_all_trains_are_speeding =
    trains.forall(t =>
      advance(t).strongFair((train_is_in_state, resource_occupancy, destination))
    ) implies eventually(all_trains_are_speeding)

  // Some other train has declared the source of t as its destination.
  def another_train_going_to_its_source(t: Train): bool =
    trains.exists(other =>
      (other != t) and
      match destination.get(other) {
        | GoingTo(d) => d == source(t)
        | UNDECLARED => false
      }
    )

  // Each train is approaching, every resource is free, and each destination
  // is one of the three directions other than that train's source.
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

// Move this train: whichever of the four actions accepts it runs.
action advance(t: Train): bool = any {
  choose_a_approaching_train(t),
  choose_a_siding_train(t),
  choose_a_bypassing_train(t),
  choose_a_crossing_train(t),
}

// One train is chosen, then advanced.
action choose_a_train = all {
  nondet t = oneOf(trains)
  advance(t)
}

  // Disabled arms and the frozen destination share these. discard assigns every
  // state variable so TLC sees a complete successor. grant updates the train
  // state and the occupancy and leaves destination unchanged.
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

  // t is passed in. A train that is not approaching, or whose source principal
  // is occupied, is discarded. That is the same candidate set oneOf used to draw
  // from. If any other train's destination is t's source, t goes to its own
  // siding. Otherwise the movement completes in this transition:
  //   a crossing path enters IS_CROSSING, holding its source principal and CROSSING
  //   a bypass path arrives at IS_IN_BYPASS, holding that bypass
  // t's destination is not changed.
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

  // t is passed in. A train that is not in a siding is discarded. From the
  // siding, t either enters CROSSING or a bypass attached to its principal.
  // Any other case discards t. Leaving the siding frees it.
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

  // True when t has a declared destination and that principal is free.
  def destination_track_is_free(t: Train): bool =
    match destination.get(t) {
      | GoingTo(dest) => resource_occupancy.get(Track(principal_track(dest))) == None
      | UNDECLARED => false
    }

  // t is passed in. A train that is not in a bypass, or whose destination
  // principal is occupied, is discarded. That is the same candidate set oneOf
  // used to draw from. SPEEDING releases every resource: the bypass is freed,
  // and the destination track is not held afterwards.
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

  // t is passed in. A train that is not in CROSSING is discarded. A train in
  // CROSSING has already taken its crossing movement. Reaching SPEEDING
  // releases the principal and CROSSING it still holds.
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

  // One coordination step: whichever of the four choices is enabled.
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

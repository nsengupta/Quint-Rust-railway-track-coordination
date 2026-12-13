# Verbose Quint Connect replay

Command:

    QUINT_VERBOSE=1 cargo test --bin driver replay_specification -- --nocapture

QUINT_VERBOSE is compiled into quint-connect, so that crate was rebuilt with the variable set. Level 1 prints each trace, each step's action, the nondeterministic picks, and the next state. The listing below is that test output.

Seed 0xb8d4a72f, 10 traces, up to 20 steps. Result: passed.

```
== Running model based tests for replay_specification
   Generating 10 traces using `0xb8d4a72f` as random seed ...
   Replaying traces ...
   [Trace 1]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: W
   + destN: S
   + destS: W
   + destW: N
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 4]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 5]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> Some(TrainN), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> Some(TrainN), Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_CROSSING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 6]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> Some(TrainN), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> Some(TrainN), Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_CROSSING, TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 7]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 8]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_BYPASS(N_W))

   [Step 9]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(N_W))

   [Step 10]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 2]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: S
   + destN: W
   + destS: W
   + destW: N
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_APPROACHING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_APPROACHING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 4]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 5]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_APPROACHING)

   [Step 6]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainN), Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_BYPASS(N_W), TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_APPROACHING)

   [Step 7]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_APPROACHING)

   [Step 8]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_APPROACHING)

   [Step 9]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 10]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(N_W))

   [Step 11]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(W), TrainS -> GoingTo(W), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 3]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: S
   + destN: S
   + destS: W
   + destW: E
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 4]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 5]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 6]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_APPROACHING)

   [Step 7]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_APPROACHING)

   [Step 8]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 9]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> Some(TrainW), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> Some(TrainW))
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_CROSSING)

   [Step 10]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(W), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 4]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: W
   + destN: E
   + destS: W
   + destW: S
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 3]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 4]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_APPROACHING, TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 5]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 6]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> Some(TrainE), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> Some(TrainE), Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_CROSSING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 7]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> Some(TrainE), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> Some(TrainE), Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_CROSSING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_SPEEDING, TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 8]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_SPEEDING, TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 9]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 10]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 11]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 5]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: S
   + destN: S
   + destS: E
   + destW: S
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 4]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 5]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 6]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainS), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_BYPASS(S_E), TrainW -> IS_APPROACHING)

   [Step 7]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_APPROACHING)

   [Step 8]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 9]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(S), TrainS -> GoingTo(E), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 6]
   [Step 0]
   Action taken: init
   Nondet picks:
   + destE: W
   + destN: S
   + destS: N
   + destW: S
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_APPROACHING, TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 3]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_APPROACHING, TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 4]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 5]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> Some(TrainN), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> Some(TrainN), Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_CROSSING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 6]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> Some(TrainN), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> Some(TrainN), Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_CROSSING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_BYPASS(S_W))

   [Step 7]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_BYPASS(S_W))

   [Step 8]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> Some(TrainS), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> Some(TrainS), Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_CROSSING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 9]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 10]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 7]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: S
   + destN: E
   + destS: E
   + destW: E
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 4]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_SPEEDING)

   [Step 5]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_APPROACHING, TrainW -> IS_SPEEDING)

   [Step 6]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_SPEEDING)

   [Step 7]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_SPEEDING)

   [Step 8]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> Some(TrainS), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_BYPASS(S_E), TrainW -> IS_SPEEDING)

   [Step 9]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(E), TrainW -> GoingTo(E))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 8]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: S
   + destN: E
   + destS: N
   + destW: N
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 4]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 5]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_IN_BYPASS(N_W))

   [Step 6]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_IN_BYPASS(N_W))

   [Step 7]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> Some(TrainE), Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(S_E), TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_BYPASS(N_W))

   [Step 8]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_BYPASS(N_W))

   [Step 9]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> Some(TrainS), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> Some(TrainS), Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_CROSSING, TrainW -> IS_IN_BYPASS(N_W))

   [Step 10]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> Some(TrainW), Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(N_W))

   [Step 11]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(S), TrainN -> GoingTo(E), TrainS -> GoingTo(N), TrainW -> GoingTo(N))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 9]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: W
   + destN: E
   + destS: W
   + destW: S
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 4]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 5]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainS), CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_IN_BYPASS(S_W), TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 6]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> Some(TrainW), Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_SPEEDING, TrainW -> IS_IN_SIDING(W_SIDING))

   [Step 7]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainN), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_IN_BYPASS(N_E), TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 8]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 9]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> Some(TrainE), Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_SIDING(E_SIDING), TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Step 10]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> Some(TrainE), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> Some(TrainE), Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_CROSSING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Step 11]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(W), TrainN -> GoingTo(E), TrainS -> GoingTo(W), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [Trace 10]
   [Step 0]
   Action taken: step
   Nondet picks:
   + destE: N
   + destN: S
   + destS: N
   + destW: S
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_APPROACHING, TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 1]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_APPROACHING, TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 2]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainE), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(N_E), TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_APPROACHING, TrainW -> IS_APPROACHING)

   [Step 3]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainE), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> Some(TrainN), Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(N_E), TrainN -> IS_IN_SIDING(N_SIDING), TrainS -> IS_APPROACHING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 4]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainE), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> Some(TrainN), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> Some(TrainN), Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(N_E), TrainN -> IS_CROSSING, TrainS -> IS_APPROACHING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 5]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainN
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainE), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(N_E), TrainN -> IS_SPEEDING, TrainS -> IS_APPROACHING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 6]
   Action taken: choose_a_approaching_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> Some(TrainE), Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_IN_BYPASS(N_E), TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_BYPASS(S_W))

   [Step 7]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainE
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> Some(TrainS), Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_IN_SIDING(S_SIDING), TrainW -> IS_IN_BYPASS(S_W))

   [Step 8]
   Action taken: choose_a_siding_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> Some(TrainS), Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> Some(TrainS), Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_CROSSING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 9]
   Action taken: choose_a_crossing_train
   Nondet picks:
   + t: TrainS
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> Some(TrainW), CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_IN_BYPASS(S_W))

   [Step 10]
   Action taken: choose_a_bypassing_train
   Nondet picks:
   + t: TrainW
   Next state:
   + destination: Map(TrainE -> GoingTo(N), TrainN -> GoingTo(S), TrainS -> GoingTo(N), TrainW -> GoingTo(S))
   + resource_occupancy: Map(Bypass(N_E) -> None, Bypass(N_W) -> None, Bypass(S_E) -> None, Bypass(S_W) -> None, CROSSING -> None, Siding(E_SIDING) -> None, Siding(N_SIDING) -> None, Siding(S_SIDING) -> None, Siding(W_SIDING) -> None, Track(E_TRACK) -> None, Track(N_TRACK) -> None, Track(S_TRACK) -> None, Track(W_TRACK) -> None)
   + train_is_in_state: Map(TrainE -> IS_SPEEDING, TrainN -> IS_SPEEDING, TrainS -> IS_SPEEDING, TrainW -> IS_SPEEDING)

   [OK] replay_specification
test connect_replay::replay_specification ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.09s

```

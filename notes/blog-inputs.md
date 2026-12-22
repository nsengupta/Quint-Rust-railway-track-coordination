# Blog inputs and technical notes

Consolidated notes for the next phase of this proof-of-concept, and for recollecting how the junction, the Quint specification, the Rust implementation, Quint Connect, and the display board fit together.

The operating rules live in [`Railway_junction_coordination_protocol_0.1.md`](../Railway_junction_coordination_protocol_0.1.md). The public overview is [`README.md`](../README.md). Recordings of the display board are [`live-junction-display.mp4`](live-junction-display.mp4) and [`live-junction-display.gif`](live-junction-display.gif).

## Where the project stands

The protocol, the Quint model, the Rust transitions, a passing Quint Connect replay, a round-robin runner, and a Ratatui display board are in place.

- Specification: [`specs/train_junction.qnt`](../specs/train_junction.qnt), module `TrainJunction`.
- Library: `src/lib.rs`, with junction types and actions under `src/lib/junction_participants/`.
- Runner: `src/bin/train_junction.rs`.
- Display board: `src/bin/displayboard.rs`.
- Quint Connect driver: `src/bin/driver/`.

TLC checked `coordination_invariant` and `eventually_all_trains_are_speeding` under `advance(t).weakFair` for every train. No violation, 13,899 distinct states, depth 13.

The package and default binary were renamed from `single_track_train_junction` to `train_junction`. The Quint module was renamed from `SingleTrackTrainJunction` to `TrainJunction`.

## Objectives of the work

1. Get the Quint specification right: safety, liveness, and fairness.
2. Implement the same transitions in Rust, with types and action names that follow the specification, and check them with Quint Connect.
3. Understand the gaps between Quint’s view of the system and a concrete Rust scheduler and display.

The use case is original. Quint’s own examples were left as they are.

## Junction, trains, and routes

Four approaches meet at CROSSING: N, E, S, and W. North–South and East–West are single tracks. Each approach has its own siding. Adjacent approaches are joined by a bypass, so a corner route can avoid CROSSING.

A run always starts with four trains: `TrainN`, `TrainS`, `TrainE`, `TrainW`. Each source is fixed by the train’s name. Each destination is chosen at the start and stays fixed. An opposite destination uses the principal track and CROSSING. An adjacent destination uses the matching bypass, named `N_E`, `N_W`, `S_E`, or `S_W`.

At the end of a successful run every train is `SPEEDING`: it has left the coordination area and holds no resource.

The protocol allows a passage with fewer than four trains. This repository always starts with all four present.

## Why Quint

The junction is a synchronization problem of resources and occupants. A train occupies a track, siding, bypass, or CROSSING. Another train that needs the same resource waits. Every train must still leave.

The model has to keep state, name the transitions, and support safety, liveness, and fairness. Those properties are what the Quint specification is for.

## Development path

1. Write the railway protocol: layout, routes, occupancy, safety, and fairness.
2. Write the Quint specification from that protocol and run `quint verify` until the invariants and the temporal property hold.
3. Build a Rust skeleton whose types and actions follow the specification.
4. Connect that skeleton to the specification with Quint Connect.
5. Change the Rust code by hand wherever a replay disagrees with the specification, keeping the action names readable.
6. Repeat the skeleton, replay, and repair loop until the sampled traces agree.
7. Emit a run trace from the Rust library and feed it to the display board over a Unix domain socket.

Early in the work the Rust crate held only types, layout functions, and `Junction::initial`. The four `choose_*` actions, the invariants, and the driver were still missing. That gap analysis is historical. Those actions and the driver now exist.

## Safety, liveness, and the stuttering case

Safety invariants keep two trains off the same resource. Liveness asks that every train eventually reach `SPEEDING`.

`eventually(all_trains_are_speeding)` alone is not enough. On 5 December 2026, TLC checked that property and found a stuttering trace:

- Train E was going to N and stood on bypass `N_E`.
- `N_TRACK` was free, so Train E could move.
- Train N, Train S, and Train W were already `SPEEDING`.

`choose_a_bypassing_train` could send Train E to `SPEEDING` and release the bypass. The run stuttered instead. Nothing required an enabled step to be taken, so TLC closed the behavior there. The trains were safe, and the junction did not progress.

`step.weakFair(...)` was added after that trace. A step that stays enabled is eventually taken. TLC then found no violation, over 12,627 distinct states, to depth 13.

## Fairness history

The fairness change did not follow a TLC failure of `weakFair`. TLC failed the property that had no fairness assumption, on the stuttering trace above. `weakFair` of `step` was the fix for that stutter.

`weakFair` of `step` was then replaced for a different reason. On 10 December the question was how to apply fairness to every train. `step.weakFair` says that if some step stays enabled, some step is taken. It does not say which train is chosen.

While each `choose_*` action drew its own train with `nondet t = oneOf(...)`, a fairness formula could not name “move this train.” The train became a parameter. `choose_a_train` is the only action that chooses: `nondet t = oneOf(trains)` and then `advance(t)`. `advance(t)` is whichever of the four `choose_*` actions accepts that train. A train in the wrong phase is discarded. That discard is the old `oneOf` filter, moved inside the action so the enabled moves stay the same.

On 13 December the property assumed `advance(t).strongFair` for every train: if that train is enabled infinitely often, it moves infinitely often. That change was committed as `f0935bd`. The Rust round-robin scheduler was written on 14 December. The scheduler is one policy that meets a per-train fairness assumption for a single run. It is not what showed that `strongFair` was needed.

On 21 December the property was set to `advance(t).weakFair` for every train. In this junction each train only moves forward, and each has only a few moves. A train that can still move, and that nothing else disables, stays enabled. Weak fairness of `advance(t)` then requires that train to move. TLC checked `coordination_invariant` and `eventually_all_trains_are_speeding` under that assumption and found no violation, over 13,899 distinct states, to depth 13.

The current temporal property is:

```quint
temporal eventually_all_trains_are_speeding =
  trains.forall(t =>
    advance(t).weakFair((train_is_in_state, resource_occupancy, destination))
  ) implies eventually(all_trains_are_speeding)
```

A train that stays enabled must be given a chance to move.

## Two different schedulers

Quint’s scheduler is not Rust’s scheduler.

In the specification, `choose_a_train` draws a train with `oneOf(trains)` and then calls `advance(t)`. That `oneOf` is the model’s nondeterminism. TLC explores every enabled choice. The temporal property assumes fairness of `advance(t)` for every train.

Quint Connect replays finite sampled traces and compares the Rust state with the specification state after every step. It does not check the fairness assumption. A finite Rust run cannot prove the temporal property. TLC is the check that a weakly fair scheduler of each train’s move makes every train reach `IS_SPEEDING`.

The Rust runner uses round-robin. An enabled train is chosen at least once every four decisions. That policy meets the per-train fairness assumption for one run. It does not explore the model, and a finished Rust run does not check the temporal property.

## Spec `step` and the Rust move

In the Quint script, one coordination step is:

```quint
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

action step = choose_a_train
```

`step` is `choose_a_train`. That action draws one train and then calls `advance(t)`. A train in the wrong phase, or whose next resource is held, is discarded. If every train is discarded, `step` is disabled.

The Rust library has the same move of one train:

```rust
pub fn advance(self, t: Train) -> Result<Self, ActionDisabled> {
    self.choose_a_approaching_train(t)
        .or_else(|_| self.choose_a_siding_train(t))
        .or_else(|_| self.choose_a_bypassing_train(t))
        .or_else(|_| self.choose_a_crossing_train(t))
}
```

`Junction::advance(t)` tries the same four actions, in the same order. Success produces the next `Junction`. Failure is `ActionDisabled`, the Rust form of a discarded Quint action.

`ScheduledJunction::step` first asks `can_advance` for every train, then lets round-robin pick one enabled train, then calls `advance` once. `can_advance(t)` returns whether `advance(t)` would succeed.

The equivalence is on the move of a named train. Quint `advance(t)` and Rust `Junction::advance(t)` describe the same transition. Quint `step` adds the nondeterministic choice of `t`. Rust `ScheduledJunction::step` adds a concrete choice of `t` from the trains that `can_advance`.

Siding grant: an approaching train takes its own siding when some other train’s destination is this train’s source (`another_train_going_to_its_source`). Where this train is going does not decide that. Destinations stay fixed for the whole run, so that siding grant stays required even after a train has already passed.

## Quint Connect

Quint Connect is the crate `quint-connect` 0.1.2. `Cargo.toml` depends on it. Rust refers to it as `quint_connect`. Cargo compiles it into the `driver` test binary. Trace generation is a different lookup: Quint Connect starts the `quint` program, which must be on `PATH`.

This repository uses `quint_run`, which calls `quint run`, simulates `init` and `step`, and replays random traces:

```rust
#[quint_connect::quint_run(
    spec = "specs/train_junction.qnt",
    main = "TrainJunction",
    max_samples = 10,
    max_steps = 20,
    seed = "0xb8d4a72f"
)]
fn replay_specification() -> impl quint_connect::Driver {
    CoordinationDriver::default()
}
```

The file is `src/bin/driver/connect_replay.rs`. `main` names the Quint module. `max_samples` is the number of traces. `max_steps` is the length of each trace. `seed` makes the traces repeatable.

`quint_test` is the other Quint Connect attribute. It needs the name of one `run` in the Quint file. This specification has `check_paths` and `check_init_chooses_a_legal_destination`. Those runs check path facts and the initial state. The driver does not use `quint_test`.

A person writes the test source. Quint Connect does not generate `connect_replay.rs`, `main.rs`, or `junction_trace.rs`. The `quint_run` macro writes the real `#[test]` body at compile time. `cargo test` calls `replay_specification`. Running the `driver` binary only prints:

```bash
cargo test --bin driver replay_specification -- --nocapture
```

`QUINT_VERBOSE=1` prints each trace and each action. A failed run prints the seed to repeat it.

`CoordinationDriver` holds a `Junction`. Its compared state is `JunctionTrace`: `train_is_in_state`, `resource_occupancy`, and `destination`. `step` uses `switch!`:

- `init` receives `destN`, `destS`, `destE`, and `destW`, then builds the junction with `Junction::initial`.
- `choose_a_approaching_train`, `choose_a_siding_train`, `choose_a_bypassing_train`, and `choose_a_crossing_train` each receive the train `t` and call the matching method on `Junction`.
- A trace may name the initial state `step` and omit `t`. The driver treats that as `init`.

The recorded action is the leaf `choose_*` action, not `advance` or `step`. The train is still in the `t` pick. `keep`, `discard`, and `grant` are not recorded actions. They sit inside the Rust methods.

Quint’s default Rust simulator labels the first state of some multi-trace runs `step`, even though the picks are the four destinations from `init`. The TypeScript simulator labels that same state `init`.

A passing replay means those sampled traces agree. It is not an exhaustive proof that the Rust transitions are the Quint model. The round-robin runner and the display board do not take part in the replay.

### Recorded replay results

On 8 December 2026, with `max_samples` then at 1, the replay passed. The dispatched actions were `init`, `choose_a_approaching_train`, `choose_a_siding_train`, `choose_a_bypassing_train`, and `choose_a_crossing_train`. After every step the three specification variables agreed with the Rust junction. There was no action-dispatch error and no deserialisation error.

A later verbose run used:

```bash
QUINT_VERBOSE=1 cargo test --bin driver replay_specification -- --nocapture
```

Ten traces, seed `0xb8d4a72f`, up to 20 steps. The run passed. Each step showed the recorded action, the picks, and the next state. The first state of some traces was named `step` while its picks were the four destinations. One such opening was destinations TrainE→W, TrainN→S, TrainS→W, TrainW→N, all trains `IS_APPROACHING`, every resource free. A later trace in that same run ended with every train `IS_SPEEDING` and every resource free.

## Display board and the socket

The board listens on `tmp/quint-junction-display.sock`, relative to the process working directory. Both programs must start from the same directory. The board creates `tmp` when it starts.

One Unix connection may carry the whole run. Each report is one UTF-8 line ending in a newline. The board applies lines in arrival order. A train moves only when a line about that train parses. Until the next valid line for that train, the glyph stays where the last line put it. A line that does not parse is shown in Diagnostics and moves nobody.

The socket carries junction facts: which train, where it is going, and the state it occupies. The junction does not emit a cell id. The board chooses the drawn stop when it paints the state.

Fields are separated by whitespace:

```text
TrainN E APPROACHING
TrainN E IN_SIDING N_SIDING
TrainN E IN_BYPASS N_E
TrainN S IS_CROSSING
TrainN E SPEEDING
```

| Field | Words the board accepts |
| --- | --- |
| Train | `TrainN`, `TrainS`, `TrainE`, `TrainW` |
| Destination | `N`, `E`, `S`, `W` |
| State | `APPROACHING`, `IN_SIDING` plus a siding id, `IN_BYPASS` plus a bypass id, `IS_CROSSING`, `SPEEDING` |

Siding ids: `N_SIDING`, `S_SIDING`, `E_SIDING`, `W_SIDING`. Bypass ids: `N_E`, `N_W`, `S_E`, `S_W`. The destination must not be that train’s own source.

Send the opening state, then one line per real state change, in the order the junction made the changes. `IN_SIDING` names that train’s own siding. `IN_BYPASS` names the bypass of this source and destination. `IS_CROSSING` is only for an opposite pair. `SPEEDING` means the train has left the coordination area.

On seed 3 the destinations are N→E, S→N, E→W, W→N. N, E, and W each have another train coming to their source, so their first change is their own siding. Nobody is going to S, so S stays `APPROACHING` until it can take CROSSING.

The board builds the drawing: cells along a piece, the diagnostics path, place names, the seat beside N/E/S/W, and train colour. Each principal track has the same number of cells. Each siding is one cell beside its own arm. The four bypasses form one rectangle around the crossing. `APPROACHING` is the tip of the arm. `SPEEDING` places the glyph beside the destination letter. Repeating a state does not move the train.

The runner finishes the scheduled run, prints the trace, then writes report lines to the socket with a fixed 250 millisecond gap (`DISPLAY_GAP`). The board’s `--delay <N>` holds each picture for `N` seconds; the default is 2. Those are two different waits.

The runner currently requires `--scheduler round-robin` and `--seed <N>`. The same seed draws the same four destinations. Both binaries accept `-h` and `--help`.

## Commands worth remembering

```bash
cargo test
cargo test --bin driver replay_specification -- --nocapture
cargo run --bin displayboard -- --delay 2
cargo run --bin train_junction -- --scheduler round-robin --seed 3
quint verify specs/train_junction.qnt \
  --main TrainJunction \
  --invariant coordination_invariant \
  --temporal eventually_all_trains_are_speeding
```

## Limitations to keep in view

Each train movement is an atomic action. Time spent on a track, siding, bypass, or CROSSING is outside the model. On the display board a train therefore jumps from Approaching, to Siding, to Crossing or Bypass, to Speeding.

Quint Connect compares sampled traces. Fairness is assumed in the Quint temporal property and realised in Rust by round-robin. The display board shows one scheduled run.

## Media kept with these notes

- [`live-junction-display.mp4`](live-junction-display.mp4)
- [`live-junction-display.gif`](live-junction-display.gif)

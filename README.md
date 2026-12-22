# Single-track railway junction

This repository models a four-way railway junction: a Quint specification of the coordination rules, a Rust implementation of the same transitions, a Quint Connect replay that checks the two against each other, and a Ratatui display board that draws one scheduled run.

The operating rules are stated in [`Railway_junction_coordination_protocol_0.1.md`](Railway_junction_coordination_protocol_0.1.md). That protocol is the source of the layout, the occupancy rules, and the safety and fairness requirements used below. An accompanying blog is in [here](https://nsengupta.github.io/blog/quint-modeling-single-track-railway-junction-1/).

## Objective

The project has three aims:

1. Write a Quint specification of the junction that is safe, live, and fair.
2. Implement the same transitions in Rust, with types and action names that follow the specification, and check them with [Quint Connect](https://github.com/quint-co/quint-connect).
3. See how a scheduled Rust run behaves, including the gaps between Quint’s view of the system and a concrete scheduler.

## Junction layout

The protocol opens with the physical layout:

> The junction has four named approaches: **N**, **E**, **S**, and **W**.
>
> There are two principal single-line tracks:
>
> - **NS** — the bidirectional track connecting N and S.
> - **EW** — the bidirectional track connecting E and W.
>
> The principal tracks NS and EW intersect at **CROSSING**. CROSSING is a separate, exclusive resource: at most one train may occupy it at a time.

Each approach has its own siding. Adjacent approaches are joined by a bypass, so a train turning a corner can avoid CROSSING.

```text
                                      N
                                       │
                                       ┌─┐
                                       │ │N-Siding
                                       │ │
                                       └─┘
                                       │
                                       │
                                       │
                             ┌─────────┼────────┐
        W-Siding        W-N Bypass     │        │N-E Bypass
      ┌─────────┐            │         │        │
W ────└─────────┘────────────┼──────CROSSING────┼─────────────────┌───────┐── E
                             │         │        │                 └───────┘
                     S-W Bypass        │        │E-S Bypass        E-Siding
                             └─────────┼────────┘
                                       │
                                       │
                                       │
                                       │
                                       │
                                     ┌─┐
                                     │ │
                             S-Siding│ │
                                     └─┘
                                       │
                                       S
```

The protocol records the operating assumptions of the railway. The ones that shape this model include:

> - **No approach queues:** Two successive trains do not approach on the same approach. There is no queue of trains waiting behind another train on an approach.
> - **Single-track lines:** Every line in the layout is single-track and can accommodate at most one train at a time.
> - **No reversal:** A train never reverses direction.
> - **No failures:** Trains do not suffer mechanical failures during their passage through the coordination area.
> - **Finite movement:** Once a train is permitted to make a movement, it completes that movement in finite time.

A train named by its source — `TrainN`, `TrainS`, `TrainE`, `TrainW` — declares a destination when the run starts. The protocol fixes the route from that pair namely `(source, destination)`:

> - If its destination is the opposite approach, it travels along the corresponding principal track and through CROSSING.
> - If its destination is an adjacent approach, it uses the corresponding bypass and does not enter CROSSING.

## Why sidings and bypasses exist, and why CROSSING is exclusive

The junction is a problem of resources and occupants. The protocol requires exclusive occupancy of every line:

> All lines in the junction layout are single-track. Each principal track, bypass, and siding can be occupied by at most one train at a time. CROSSING can also be occupied by at most one train at a time.

> [!IMPORTANT]
> A train that needs a resource - held by another train - waits. Yet, Every train must still leave the junction.

**Sidings** give a train a place to wait off the principal track. The protocol allows that choice:

> The coordination software may instruct an approaching train either to proceed on its route or to enter its own siding.
>
> A train may enter only its own siding. Each siding can accommodate at most one train at a time.
>
> A train in a siding may wait there until the coordination software determines that it can resume its journey safely and fairly.

In this model, an approaching train takes its own siding when another train’s destination is this train’s source. The siding keeps that train off a track that another train may need, and it keeps the principal track free for a train that can already move. A train leaving a siding rejoins its own principal track:

> When a train leaves its siding, it must rejoin its own principal track. It cannot move directly from the siding to a bypass.

**Bypasses** let a corner route avoid CROSSING. `TrainN` going to E uses `N_E`. The protocol states both the freedom and the remaining wait:

> Each bypass is a separate single-track route and is usable in either direction. A bypass avoids **CROSSING** entirely.
>
> A train may use a bypass while another train occupies CROSSING. CROSSING occupancy by itself does not prevent a bypass movement.
>
> However, a bypass train may enter its destination principal track only when that track is free. If the destination track is occupied, the train remains waiting on the bypass.

**CROSSING** is the shared centre of the two through routes. Exclusive access is required because both through routes need that one resource:

> A train whose route is between opposite approaches must use CROSSING. It may leave its siding and begin that movement only when both its required principal track and CROSSING are free.
>
> CROSSING remains occupied by a train until that train reaches SPEEDING. It is not released merely because the train has physically passed the centre of the intersection.

A second through train waits until that occupancy is released.

Those layout rules serve three properties.

**Safety.** The protocol lists the occupancy restrictions and then states:

> Safety must not be sacrificed to improve throughput or reduce waiting time.

Each resource has at most one occupant. Two trains stay off the same track. A train enters CROSSING only when CROSSING is free.

**Liveness.** Every train eventually leaves the junction and proceeds toward its destination. The protocol names that terminal condition:

> When a train reaches **SPEEDING**, it has completed its passage through the coordination area.

A run that stops while a train can still move fails this property.

**Fairness.** The protocol requires progress for a train that remains able to move:

> The coordination software must provide **fair access to contested resources**, including the single-track resources required by competing train movements.
>
> A train that remains eligible to proceed must not be postponed indefinitely while other trains continue to receive opportunities to move.
>
> Fairness does not override safety. A train may proceed only when all resources required for its next movement are available and the movement is safe.

In the specification, weak fairness of `advance(t)` for every train is what makes liveness hold. The Rust runner uses round-robin so that an enabled train is chosen within four decisions.

## How the specification and implementation interpret the junction

The Quint specification and the Rust implementation read the junction with these working assumptions:

- A run begins with all four trains approaching: `TrainN`, `TrainS`, `TrainE`, and `TrainW`, each in `IS_APPROACHING`, with every resource free.
- Each train’s source is its name. Its destination is chosen at the start and stays fixed for the passage. The protocol states: “Each train's destination is declared when it approaches the junction. Its destination never changes during its passage through the coordination area.”
- An opposite pair uses CROSSING. An adjacent pair uses the joining bypass.
- A train may wait while approaching, in its own siding, or on a bypass. Waiting on a principal track or inside CROSSING is outside the allowed states.
- A train that is permitted to move completes that movement in one step.
- `SPEEDING` means the train has left the coordination area and holds no resource.

## Workflow followed during development

1. Write the railway protocol: layout, routes, occupancy, safety, and fairness.
2. Write the Quint specification from that protocol and run `quint verify` until the invariants and the temporal property hold.
3. Build a Rust skeleton whose types and actions follow the specification.
4. Connect that skeleton to the specification with Quint Connect, so recorded Quint steps replay against the Rust junction.
5. Change the Rust code by hand wherever a replay disagrees with the specification, keeping the action names and composition readable.
6. Repeat the skeleton, replay, and repair loop until the sampled traces agree.
7. Emit a run trace from the Rust library and feed it to the display board over a Unix domain socket.

Quint Connect checks finite sampled traces. The specification itself, including fairness, is checked with Quint’s verifier. A finished Rust run is one scheduled passage of that specification.

## Display board

A recording of the display board will go here.

<!-- placeholder: Displayboard video clip -->

## Source code structure

| Path | Role |
| --- | --- |
| [`Railway_junction_coordination_protocol_0.1.md`](Railway_junction_coordination_protocol_0.1.md) | Operating rules for the junction: layout, routes, occupancy, safety, and fairness |
| [`specs/train_junction.qnt`](specs/train_junction.qnt) | Quint specification of those rules |
| [`Cargo.toml`](Cargo.toml) | Package manifest. Depends on `quint-connect` (imported in Rust as `quint_connect`), `ratatui`, `serde`, and `anyhow` |
| [`src/lib.rs`](src/lib.rs) | Library root. Re-exports the junction, the scheduler, and the display-report helpers |
| [`src/lib/junction_participants/`](src/lib/junction_participants/) | Trains, paths, resources, `Junction`, and the Quint-named actions |
| [`src/lib/scheduler.rs`](src/lib/scheduler.rs) | Round-robin `ScheduledJunction` and `RunTrace` |
| [`src/lib/display_feed.rs`](src/lib/display_feed.rs) | Socket path and the report lines written to the display board |
| [`src/bin/train_junction.rs`](src/bin/train_junction.rs) | Default binary. Runs one scheduled passage and publishes the trace |
| [`src/bin/displayboard.rs`](src/bin/displayboard.rs) | Ratatui board that draws reports from the socket |
| [`src/bin/driver/`](src/bin/driver/) | Quint Connect driver and the `replay_specification` test |
| [`notes/blog-inputs.md`](notes/blog-inputs.md) | Consolidated technical notes for the write-up and later work |

`Cargo.toml` depends on `quint-connect`. That crate is compiled into the `driver` test binary. The replay also needs the `quint` program on `PATH`, because Quint Connect starts `quint run` to generate traces.

## Quint actions and the Rust structure

The specification names one train’s move as `advance(t)`, composed from four phase actions. The Rust library uses the same names and the same composition, so a reader can follow a Quint step into the matching method.

```quint
action advance(t: Train): bool = any {
  choose_a_approaching_train(t),
  choose_a_siding_train(t),
  choose_a_bypassing_train(t),
  choose_a_crossing_train(t),
}
```

```rust
pub fn advance(self, t: Train) -> Result<Self, ActionDisabled> {
    self.choose_a_approaching_train(t)
        .or_else(|_| self.choose_a_siding_train(t))
        .or_else(|_| self.choose_a_bypassing_train(t))
        .or_else(|_| self.choose_a_crossing_train(t))
}
```

A train in the wrong phase, or whose next resource is held, is discarded. In Quint that discard is `discard`. In Rust it is `Err(ActionDisabled)`. Success is a new `Junction` , matching Quint’s `grant`.

The same pairing appears on a leaf action. An approaching through train, when no other train is going to its source, enters CROSSING and holds the source principal:

```quint
all {
  resource_occupancy.get(CROSSING) == None,
  grant(
    train_is_in_state.set(t, IS_CROSSING),
    resource_occupancy
      .set(Track(principal_track(origin)), Some(t))
      .set(CROSSING, Some(t))
  ),
}
```

```rust
MaybeBypass::NoBypass => {
    let track = RailResource::Track(principal_track(source(t)));
    let mut next_state = self.train_is_in_state;
    next_state.set(t, TrainState::IS_CROSSING);
    let mut next_occupancy = self.resource_occupancy;
    next_occupancy.set(track, MaybeOccupiedBy::Some(t));
    next_occupancy.set(RailResource::CROSSING, MaybeOccupiedBy::Some(t));
    Ok(self.grant(next_state, next_occupancy))
}
```

Quint’s `step` still draws the train with `oneOf(trains)`. The Rust runner asks `can_advance` for every train, lets round-robin pick one enabled train, then calls `advance` once. After that choice, both sides record the same move of that named train.

## Display board and the junction

The junction library and the display board are separate programs. They share a Unix domain socket and a small line protocol.

1. `cargo run --bin displayboard` listens on `tmp/quint-junction-display.sock`, relative to the working directory. The board creates `tmp` when it starts.

2. `cargo run --bin train_junction -- --scheduler round-robin --seed <N>` builds one initial `Junction`, runs `ScheduledJunction` until idle, and keeps a `RunTrace`: destinations, one frame of train states per step, and the train that moved.

3. `display_reports` turns that trace into lines. The opening frame reports each train. Each later line is one real state change:

   ```text
   TrainN E APPROACHING
   TrainN E IN_SIDING N_SIDING
   TrainN E IN_BYPASS N_E
   TrainN E SPEEDING
   ```

4. The runner connects to the socket and writes those lines, with a short gap between them.

5. The board applies each line in order. A train glyph moves only when a line names that train. The board chooses the drawn cell from the reported state. Each line names the train, its destination, and its state.

Both programs must be started from the same directory. We start the board first. If the board is not listening, the runner still prints the trace and reports that the socket was unavailable.

## Toolchains

After cloning this repository, we need the following tools on the machine that will build and run it.

### Rust

We need a current stable Rust toolchain: `rustc` and `cargo`. The package uses edition 2021. `cargo` builds the library, runs the tests, and starts the binaries.

```bash
rustc --version
cargo --version
```

### Quint

We need the `quint` command on `PATH` to verify the specification and to replay traces through Quint Connect. Quint Connect starts `quint run` during `cargo test --bin driver`.

```bash
quint --version
```

### Unix domain sockets and a terminal

The display board and the junction runner talk through a Unix domain socket, so we run them on a Unix-like system. The board is a Ratatui program and needs a terminal large enough for the junction drawing. We press `q` to quit the board.

## How to run

From the repository root, we can print the options of either interactive binary:

```bash
cargo run --bin train_junction -- -h
cargo run --bin displayboard -- -h
```

Library and binary tests:

```bash
cargo test
```

Replay sampled Quint traces against the Rust junction:

```bash
cargo test --bin driver replay_specification -- --nocapture
```

`QUINT_VERBOSE=1` prints each generated trace and action.

Watch one scheduled run. In one terminal:

```bash
cargo run --bin displayboard -- --delay 2
```

In another terminal, from the same directory:

```bash
cargo run --bin train_junction -- --scheduler round-robin --seed 3
```

`Cargo.toml` sets `default-run = "train_junction"`, so `cargo run -- --scheduler round-robin --seed 3` starts the same junction binary. The `--bin train_junction` form names that binary explicitly.

### Command-line options

| Binary | Option | Meaning |
| --- | --- | --- |
| `train_junction` | `--scheduler round-robin` | Required. The runner currently accepts this one policy. Round-robin walks `TrainN`, `TrainS`, `TrainE`, `TrainW` and moves the next enabled train. |
| `train_junction` | `--seed <N>` | Required. `N` is an unsigned integer. The runner draws each train’s destination from that seed. The same `N` always draws the same four destinations, so a run can be repeated. A different `N` draws a different destination set. |
| `train_junction` | `-h`, `--help` | Print the usage text and exit. |
| `displayboard` | `--delay <N>` | Optional. `N` is a whole number of seconds. After the board paints one report, it holds that picture for `N` seconds before applying the next report. The default is `2`. `--delay 0` draws every report that is already waiting. |
| `displayboard` | `-h`, `--help` | Print the usage text and exit. |

Check the specification with Quint:

```bash
quint verify specs/train_junction.qnt \
  --main TrainJunction \
  --invariant coordination_invariant \
  --temporal eventually_all_trains_are_speeding
```

## Limitations

Each train movement is an atomic action. The model leaves out time spent on a track, in a siding, on a bypass, or in CROSSING. On the display board a train therefore jumps from Approaching, to Siding, to Crossing, to Speeding. Positions along a piece are a drawing choice of the board.

A few further limits follow from the same discrete model:

- The protocol allows a passage that involves fewer than four trains. Section 2 says: “A situation may contain any subset of the four trains, including no approaching train or just one approaching train.” Section 10 repeats that “a particular operation may involve any subset of these trains.” This repository always starts a run with all four trains present: `TrainN`, `TrainS`, `TrainE`, and `TrainW`.
- Quint Connect compares sampled traces. A passing replay is agreement on those traces.
- Fairness is assumed in the Quint temporal property and realised in Rust by round-robin. The Connect replay compares states after each recorded step.
- The display board shows one scheduled run. Exploring the specification is the job of Quint’s verifier.

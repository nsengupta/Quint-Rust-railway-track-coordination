# Blog draft

Notes for an accompanying write-up of this proof-of-concept. New observations are added only after asking.

## Where the project stands

The protocol document, the Quint model, the Rust transitions, and a passing Quint Connect replay are in place. TLC has also checked the current script: `coordination_invariant` and `eventually_all_trains_are_speeding` under `advance(t).strongFair` for every train. No violation, 12,627 distinct states, depth 13. A round-robin scheduler, a `main` that runs the junction, position output, and a Ratatui view are still ahead.

## Parameterizing the actions

While each `choose_*` action drew its own train with `nondet t = oneOf(...)`, the caller could not pass a train, and a fairness formula could not name "move this train." The train is now a parameter. `choose_a_train` is the only action that chooses: `nondet t = oneOf(trains)` and then `advance(t)`.

`advance(t)` is whichever of the four actions accepts that train. A train in the wrong phase is discarded. That discard is the old `oneOf` filter, moved inside the action so the enabled moves stay the same.

## What Quint Connect does and does not do

Quint Connect replays finite sampled traces and compares the Rust state with the spec state after every step. A passing run means those traces agree. It is not an exhaustive proof that the Rust transitions are the Quint model.

The recorded action is the leaf `choose_*` action, not `advance` or `step`. The train is still in the `t` pick. Connect does not check `strongFair`.

Quint's default Rust simulator labels the first state of some multi-trace runs `step`, even though the picks are the four destinations from `init`. The TypeScript simulator labels that same state `init`. The driver treats a `step` whose picks are the destinations as `init`.

## Two different schedulers

In Quint, `oneOf` is the model's nondeterminism. TLC explores every enabled choice. `advance(t).strongFair` removes unfair infinite runs from the property: a train enabled infinitely often must move infinitely often.

A Rust round-robin is one concrete policy that meets that assumption for a single run. It does not explore the model. A finite Rust run cannot prove the temporal property. TLC is the check that a strongly fair scheduler makes every train reach `IS_SPEEDING`.

The current `main` does not run the model. It builds one initial state and prints paths.

## Supplementary: one verbose replay

`notes/replay-verbose-1.md` is the level-1 listing from:

    QUINT_VERBOSE=1 cargo test --bin driver replay_specification -- --nocapture

Ten traces, seed `0xb8d4a72f`, up to 20 steps. The run passed. Each step shows the recorded action, the picks, and the next state. The first state of some traces is named `step` while its picks are the four destinations.

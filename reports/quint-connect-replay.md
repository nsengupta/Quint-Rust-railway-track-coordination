# Quint Connect replay

Stored after `cargo test --bin driver replay_specification -- --nocapture` on 8 Dec 2026.

The test is [`src/bin/driver/connect_replay.rs`](../src/bin/driver/connect_replay.rs). It uses the driver in [`src/bin/driver/main.rs`](../src/bin/driver/main.rs) and compares each step with [`src/bin/driver/junction_trace.rs`](../src/bin/driver/junction_trace.rs). The specification was not edited. The junction transitions were not edited.

Command recorded by Quint Connect:

```text
== Running model based tests for replay_specification
   Generating 1 traces using `0xb8d4a72f` as random seed ...
   Replaying traces ...
   [OK] replay_specification
test connect_replay::replay_specification ... ok
```

The seed is pinned in the test as `0xb8d4a72f`, so the same trace can be generated again.

## Trace generation

Quint generated one trace. `max_samples` is 1 and `max_steps` is 20. The module is `SingleTrackTrainJunction`. The specification file is `specs/single_track_train_junction.qnt`. Quint Connect reported no generation error.

## Replay

The driver replayed that trace. `[OK] replay_specification` means every recorded step was accepted. The dispatched actions are `init`, `choose_a_approaching_train`, `choose_a_siding_train`, `choose_a_bypassing_train`, and `choose_a_crossing_train`. No unimplemented-action error was raised.

## State comparison

Comparison ran after every transition. Quint Connect treats a mismatch as `State invariant failed` and fails the test. The test passed, so the Rust junction and the three specification variables agreed after each step:

- `train_is_in_state`
- `resource_occupancy`
- `destination`

`mbt::actionTaken` and `mbt::nondetPicks` are removed by Quint Connect before the comparison.

## Dispatch and deserialisation

No action-dispatch error. No deserialisation error. A failure of either kind would have failed `replay_specification` before `[OK]`.

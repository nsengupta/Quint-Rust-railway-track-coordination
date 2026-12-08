//! Replays `SingleTrackTrainJunction` and compares the junction with the
//! specification after every transition.
//!
//! `cargo test --bin driver replay_specification -- --nocapture`

use super::CoordinationDriver;

#[quint_connect::quint_run(
    spec = "specs/single_track_train_junction.qnt",
    main = "SingleTrackTrainJunction",
    max_samples = 10,
    max_steps = 20,
    seed = "0xb8d4a72f"
)]
fn replay_specification() -> impl quint_connect::Driver {
    CoordinationDriver::default()
}

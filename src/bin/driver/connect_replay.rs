
use super::CoordinationDriver;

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

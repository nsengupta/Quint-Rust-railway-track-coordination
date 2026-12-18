#![allow(non_snake_case)] // Quint records `destN`, `destS`, `destE`, and `destW`.

//! Quint Connect driver. Replays a trace by passing each recorded nondeterministic
//! pick to the junction transitions. It does not choose a train itself.
//!
//! `keep`, `discard`, and `grant` are not trace actions. A Quint run with `--mbt`
//! records `init` and the four `choose_*` actions only. Those three are already
//! inside the junction transitions.
//!
//! Replay: `cargo test --bin driver -- --nocapture`

mod connect_replay;
mod junction_trace;

use anyhow::bail;
use junction_trace::{JunctionTrace, WireDirection, WireTrain};
use quint_connect::{switch, Driver, Result, State, Step};
use single_track_train_junction::{
    ActionDisabled, Destination, Destinations, Direction, IllegalDestination, Junction, Train,
};

/// Holds the junction produced by `init` and updated by each `choose_*` step.
#[derive(Default)]
struct CoordinationDriver {
    junction: Option<Junction>,
}

#[allow(dead_code)] // called from `Driver::step`, which the replay test invokes
impl CoordinationDriver {
    /// `init` picks `destN`, `destS`, `destE`, and `destW`.
    fn init(
        &mut self,
        dest_n: Direction,
        dest_s: Direction,
        dest_e: Direction,
        dest_w: Direction,
    ) -> Result<()> {
        let destination = Destinations {
            train_n: Destination::GoingTo(dest_n),
            train_s: Destination::GoingTo(dest_s),
            train_e: Destination::GoingTo(dest_e),
            train_w: Destination::GoingTo(dest_w),
        };
        self.junction = Some(Junction::initial(destination).map_err(illegal)?);
        Ok(())
    }

    fn choose_a_approaching_train(&mut self, t: Train) -> Result<()> {
        self.apply(t, Junction::choose_a_approaching_train)
    }

    fn choose_a_siding_train(&mut self, t: Train) -> Result<()> {
        self.apply(t, Junction::choose_a_siding_train)
    }

    fn choose_a_bypassing_train(&mut self, t: Train) -> Result<()> {
        self.apply(t, Junction::choose_a_bypassing_train)
    }

    fn choose_a_crossing_train(&mut self, t: Train) -> Result<()> {
        self.apply(t, Junction::choose_a_crossing_train)
    }

    fn apply(
        &mut self,
        t: Train,
        step: impl FnOnce(Junction, Train) -> std::result::Result<Junction, ActionDisabled>,
    ) -> Result<()> {
        let Some(junction) = self.junction else {
            bail!("trace step before init");
        };
        self.junction = Some(step(junction, t).map_err(|_| disabled(t))?);
        Ok(())
    }
}

#[allow(dead_code)]
fn illegal(error: IllegalDestination) -> anyhow::Error {
    anyhow::anyhow!(
        "illegal destination for {:?}: {:?}",
        error.train,
        error.destination
    )
}

#[allow(dead_code)]
fn disabled(t: Train) -> anyhow::Error {
    anyhow::anyhow!("action disabled for {t:?}")
}

impl State<CoordinationDriver> for JunctionTrace {
    fn from_driver(driver: &CoordinationDriver) -> Result<Self> {
        let Some(junction) = driver.junction else {
            bail!("replay has no junction state to compare");
        };
        Ok(Self::from_junction(junction))
    }
}

impl Driver for CoordinationDriver {
    type State = JunctionTrace;

    fn step(&mut self, step: &Step) -> Result {
        switch!(step {
            init(destN: WireDirection, destS: WireDirection, destE: WireDirection, destW: WireDirection) => {
                self.init(destN.into(), destS.into(), destE.into(), destW.into())?;
            },
            choose_a_approaching_train(t: WireTrain) => {
                self.choose_a_approaching_train(t.into())?;
            },
            choose_a_siding_train(t: WireTrain) => {
                self.choose_a_siding_train(t.into())?;
            },
            choose_a_bypassing_train(t: WireTrain) => {
                self.choose_a_bypassing_train(t.into())?;
            },
            choose_a_crossing_train(t: WireTrain) => {
                self.choose_a_crossing_train(t.into())?;
            },
            // With more than one trace, Quint names some initial states `step`.
            // Their picks are still the four destinations, and `t` is absent.
            step(destN: WireDirection, destS: WireDirection, destE: WireDirection, destW: WireDirection, t: WireTrain?) => {
                if t.is_some() {
                    bail!("trace named step but also picked a train");
                }
                self.init(destN.into(), destS.into(), destE.into(), destW.into())?;
            },
        })
    }
}

fn main() {
    println!(
        "replay the specification with: cargo test --bin driver replay_specification -- --nocapture"
    );
}

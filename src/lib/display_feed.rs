//! Lines the display board reads from its Unix socket.
//!
//! A line names the train, its destination, and the state it occupies.
//! A siding or bypass id is included when that state has one.
//! The board chooses the drawn stop.

use crate::scheduler::RunTrace;
use crate::{Destination, Direction, Train, TrainState, TRAINS};

/// Relative to the process working directory: `pwd/tmp/quint-junction-display.sock`.
pub const DISPLAY_SOCKET: &str = "tmp/quint-junction-display.sock";

/// `TrainN E IN_BYPASS N_E`.
pub fn display_report(train: Train, destination: Direction, state: TrainState) -> String {
    let place = match state {
        TrainState::IS_APPROACHING => "APPROACHING".to_string(),
        TrainState::IS_IN_SIDING(id) => format!("IN_SIDING {id:?}"),
        TrainState::IS_IN_BYPASS(id) => format!("IN_BYPASS {id:?}"),
        TrainState::IS_CROSSING => "IS_CROSSING".to_string(),
        TrainState::IS_SPEEDING => "SPEEDING".to_string(),
    };
    format!("{train:?} {destination:?} {place}")
}

/// The opening state of each train, then one line each time a train's state
/// differs from the previous frame. A train that did not move is omitted.
pub fn display_reports(trace: &RunTrace) -> Vec<String> {
    let mut lines = Vec::new();
    let mut seen = [None; TRAINS.len()];
    for frame in &trace.frames {
        for (index, state) in frame.iter().enumerate() {
            if seen[index] == Some(*state) {
                continue;
            }
            seen[index] = Some(*state);
            let train = TRAINS[index];
            let Destination::GoingTo(destination) = trace.destinations.get(train) else {
                continue;
            };
            lines.push(display_report(train, destination, *state));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BypassId, Destination, Destinations, Direction, Junction, RoundRobin, ScheduledJunction,
        SidingId, Train, TrainState,
    };

    fn started() -> Junction {
        Junction::initial(Destinations {
            train_n: Destination::GoingTo(Direction::E),
            train_s: Destination::GoingTo(Direction::N),
            train_e: Destination::GoingTo(Direction::W),
            train_w: Destination::GoingTo(Direction::N),
        })
        .expect("legal destinations")
    }

    #[test]
    fn a_report_names_train_destination_and_state() {
        assert_eq!(
            display_report(
                Train::TrainN,
                Direction::E,
                TrainState::IS_IN_BYPASS(BypassId::N_E),
            ),
            "TrainN E IN_BYPASS N_E"
        );
        assert_eq!(
            display_report(
                Train::TrainN,
                Direction::E,
                TrainState::IS_IN_SIDING(SidingId::N_SIDING),
            ),
            "TrainN E IN_SIDING N_SIDING"
        );
        assert_eq!(
            display_report(Train::TrainN, Direction::S, TrainState::IS_CROSSING),
            "TrainN S IS_CROSSING"
        );
        assert_eq!(
            display_report(Train::TrainN, Direction::E, TrainState::IS_SPEEDING),
            "TrainN E SPEEDING"
        );
        assert_eq!(
            display_report(Train::TrainS, Direction::W, TrainState::IS_APPROACHING),
            "TrainS W APPROACHING"
        );
    }

    #[test]
    fn each_real_state_is_one_report() {
        let mut run = ScheduledJunction::new(started(), RoundRobin::new());
        let trace = run.run_until_idle(32);
        let lines = display_reports(&trace);
        assert_eq!(
            lines,
            vec![
                "TrainN E APPROACHING",
                "TrainS N APPROACHING",
                "TrainE W APPROACHING",
                "TrainW N APPROACHING",
                "TrainN E IN_SIDING N_SIDING",
                "TrainS N IS_CROSSING",
                "TrainE W IN_SIDING E_SIDING",
                "TrainW N IN_SIDING W_SIDING",
                "TrainN E IN_BYPASS N_E",
                "TrainS N SPEEDING",
                "TrainE W IS_CROSSING",
                "TrainW N IN_BYPASS N_W",
                "TrainE W SPEEDING",
                "TrainW N SPEEDING",
                "TrainN E SPEEDING",
            ]
        );
    }

    #[test]
    fn the_socket_is_under_the_working_directory() {
        assert_eq!(DISPLAY_SOCKET, "tmp/quint-junction-display.sock");
        let resolved = std::env::current_dir().unwrap().join(DISPLAY_SOCKET);
        assert!(resolved.ends_with("tmp/quint-junction-display.sock"));
        assert_ne!(resolved.parent(), Some(std::path::Path::new("/tmp")));
    }

    #[test]
    fn an_unchanged_frame_adds_no_report() {
        let mut run = ScheduledJunction::new(started(), RoundRobin::new());
        let trace = run.run_until_idle(0);
        assert_eq!(display_reports(&trace).len(), TRAINS.len());
    }
}

use super::direction::{Direction, DIRECTIONS};
use super::resource::SidingId;

/// The four approaches. The train's name is its source, not its destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Train {
    TrainN,
    TrainS,
    TrainE,
    TrainW,
}

pub const TRAINS: [Train; 4] = [Train::TrainN, Train::TrainS, Train::TrainE, Train::TrainW];

/// `init` stores `GoingTo(d)` and never produces `UNDECLARED`.
/// The chosen destination stays for the passage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Destination {
    UNDECLARED,
    GoingTo(Direction),
}

pub fn source(t: Train) -> Direction {
    match t {
        Train::TrainN => Direction::N,
        Train::TrainE => Direction::E,
        Train::TrainS => Direction::S,
        Train::TrainW => Direction::W,
    }
}

/// The three directions other than this train's source.
pub fn legal_destinations(t: Train) -> [Direction; 3] {
    let origin = source(t);
    let mut out = [Direction::N; 3];
    let mut i = 0;
    for d in DIRECTIONS {
        if d != origin {
            out[i] = d;
            i += 1;
        }
    }
    out
}

pub fn destination_is_legal(t: Train, d: Direction) -> bool {
    legal_destinations(t).contains(&d)
}

/// The siding a coordination step may grant this train. It is not part of the
/// path. Each siding admits only the train of that approach.
pub fn own_siding(t: Train) -> SidingId {
    match t {
        Train::TrainN => SidingId::N_SIDING,
        Train::TrainE => SidingId::E_SIDING,
        Train::TrainS => SidingId::S_SIDING,
        Train::TrainW => SidingId::W_SIDING,
    }
}

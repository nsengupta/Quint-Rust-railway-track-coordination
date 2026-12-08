//! Sample entry point. Builds one legal initial state from the library.
//! The coordination loop belongs in `src/app/driver.rs`.

use single_track_train_junction::{
    resources_of, Destination, Destinations, Direction, Junction, MaybePath, TRAINS,
};

fn main() {
    let junction = Junction::initial(Destinations {
        train_n: Destination::GoingTo(Direction::E),
        train_s: Destination::GoingTo(Direction::N),
        train_e: Destination::GoingTo(Direction::W),
        train_w: Destination::GoingTo(Direction::N),
    })
    .expect("each destination is one of the other three directions");

    for train in TRAINS {
        match junction.chosen_path(train) {
            MaybePath::SomePath(p) => println!(
                "{train:?} is {:?}, path {p:?}, resources {:?}",
                junction.train_is_in_state.get(train),
                resources_of(p)
            ),
            MaybePath::NoPath => println!("{train:?} has no path"),
        }
    }
}

//! Runs one Rust scheduling policy. The junction never prints.
//! `execute` hands the finished run to the function it is given.

use single_track_train_junction::{
    legal_destinations, source, Destination, Destinations, Junction, RoundRobin, RunTrace,
    ScheduledJunction, Train, TrainState, TRAINS,
};

const STEP_LIMIT: usize = 32;

fn main() {
    let options = match Options::from_env(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    execute(options, print_run);
}

struct Options {
    seed: u64,
}

/// What one run shows. Built here, printed only by the function passed to `execute`.
struct RunView {
    scheduler: &'static str,
    seed: u64,
    trace: RunTrace,
}

fn execute(options: Options, emit: fn(&RunView)) {
    let destinations = destinations_from_seed(options.seed);
    let junction = Junction::initial(destinations).expect("each drawn destination is legal");
    let mut scheduled = ScheduledJunction::new(junction, RoundRobin::new());
    let trace = scheduled.run_until_idle(STEP_LIMIT);
    emit(&RunView {
        scheduler: "round-robin",
        seed: options.seed,
        trace,
    });
}

fn print_run(view: &RunView) {
    println!("{}", render(view));
}

fn render(view: &RunView) -> String {
    let mut text = format!("scheduler: {}\nseed: {}\n", view.scheduler, view.seed);
    for (index, train) in TRAINS.into_iter().enumerate() {
        let Destination::GoingTo(destination) = view.trace.destinations.get(train) else {
            continue;
        };
        text.push_str(&format!("{train:?}  {:?} -> {destination:?}\n", source(train)));
        text.push_str(&format!("{:?} -> ", source(train)));
        for (frame_index, frame) in view.trace.frames.iter().enumerate() {
            if frame_index > 0 {
                text.push_str(" -> ");
            }
            text.push_str(&show_state(frame[index]));
        }
        text.push('\n');
    }
    if all_speeding_trace(&view.trace) {
        text.push_str("all SPEEDING\n");
    } else {
        text.push_str("stopped before every train was SPEEDING\n");
    }
    text
}

fn show_state(state: TrainState) -> String {
    match state {
        TrainState::IS_APPROACHING => "APPROACHING".to_string(),
        TrainState::IS_IN_SIDING(id) => format!("IN_SIDING({id:?})"),
        TrainState::IS_IN_BYPASS(id) => format!("IN_BYPASS({id:?})"),
        TrainState::IS_CROSSING => "CROSSING".to_string(),
        TrainState::IS_SPEEDING => "SPEEDING".to_string(),
    }
}

fn all_speeding_trace(trace: &RunTrace) -> bool {
    trace
        .frames
        .last()
        .is_some_and(|frame| frame.iter().all(|state| *state == TrainState::IS_SPEEDING))
}

fn destinations_from_seed(mut seed: u64) -> Destinations {
    fn next_value(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        *seed
    }
    let mut draw = |train: Train| {
        let choices = legal_destinations(train);
        let index = (next_value(&mut seed) as usize) % choices.len();
        Destination::GoingTo(choices[index])
    };
    Destinations {
        train_n: draw(Train::TrainN),
        train_s: draw(Train::TrainS),
        train_e: draw(Train::TrainE),
        train_w: draw(Train::TrainW),
    }
}

impl Options {
    fn from_env<I>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut scheduler = false;
        let mut seed = None;
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--scheduler" => {
                    let name = args.next().ok_or_else(|| usage("--scheduler needs a name"))?;
                    if !name.eq_ignore_ascii_case("round-robin") {
                        return Err(usage(&format!("unknown scheduler {name}")));
                    }
                    scheduler = true;
                }
                "--seed" => {
                    let value = args.next().ok_or_else(|| usage("--seed needs a number"))?;
                    seed = Some(
                        value
                            .parse::<u64>()
                            .map_err(|_| usage(&format!("seed is not a number: {value}")))?,
                    );
                }
                other => return Err(usage(&format!("unknown argument {other}"))),
            }
        }
        if !scheduler || seed.is_none() {
            return Err(usage(
                "a scheduler name and a seed are both required",
            ));
        }
        Ok(Self {
            seed: seed.expect("checked above"),
        })
    }
}

fn usage(reason: &str) -> String {
    format!("{reason}\nusage: cargo run -- --scheduler round-robin --seed <number>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_draws_the_same_destinations() {
        assert_eq!(destinations_from_seed(1), destinations_from_seed(1));
        assert_ne!(destinations_from_seed(1), destinations_from_seed(2));
    }

    #[test]
    fn round_robin_requires_a_seed() {
        let result = Options::from_env(["--scheduler".to_string(), "ROUND-ROBIN".to_string()]);
        assert!(result.is_err());
    }

    #[test]
    fn a_round_robin_run_reports_every_train_speeding() {
        let options = Options::from_env([
            "--scheduler".to_string(),
            "round-robin".to_string(),
            "--seed".to_string(),
            "1".to_string(),
        ])
        .expect("arguments parse");
        execute(options, assert_speeding);
    }

    fn assert_speeding(view: &RunView) {
        let text = render(view);
        assert!(text.contains("scheduler: round-robin"));
        assert!(text.contains("seed: 1"));
        assert!(all_speeding_trace(&view.trace));
        assert!(text.ends_with("all SPEEDING\n"));
        for train in TRAINS {
            let Destination::GoingTo(destination) = view.trace.destinations.get(train) else {
                panic!("destination was drawn");
            };
            assert_ne!(source(train), destination);
        }
    }
}

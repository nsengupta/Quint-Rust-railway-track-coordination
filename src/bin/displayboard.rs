//! Display board for the junction.
//!
//! The frame has three boxes. The top left holds the tracks, sidings, and
//! bypasses. A train moves there only when a Unix socket report names its next
//! place. Until the next report it stays, including inside a siding, on a
//! bypass, or on the crossing. The top right lists those reports.
//! The bottom lists every train that has reported.
//!
//! A report is one line:
//! `TrainN E IN_BYPASS N_E`
//! The fields are the train, its destination, and the state. Siding lines
//! carry `IN_SIDING N_SIDING`. Crossing lines carry `IS_CROSSING` and no
//! bypass id. The same line again leaves the train where it is. The board
//! chooses the drawn stop, including the seat beside a destination letter
//! once the train is `SPEEDING`.
//!
//! The junction pane is a matrix that fills the pane. North, south, east, and
//! west are straight runs of the same length that meet at the crossing. Each
//! siding is a loop beside its own arm, joined to that arm at both ends, and
//! is drawn in its own colour. Each bypass is two arms of a rectangle around
//! the crossing, drawn in a third colour. The arms of the cross stay the
//! track colour, including where they pass through that rectangle.
//!
//! A train is drawn on one cell and stays there until the next report names
//! that train. `APPROACHING` is the cell beside the siding. The next report
//! either moves the train sideways onto the siding, or ahead onto a bypass or
//! the crossing. A through train reported `SPEEDING` without a crossing line
//! stands on the crossing for one delay first. The cell it leaves is painted
//! in that piece's colour again.
//!
//! Run it with `cargo run --bin displayboard`. Pass `--delay SECONDS` to hold
//! each picture before the next report is drawn. The default is 2 seconds.
//! `--delay 0` draws every report that is already waiting. The junction pane is
//! sized from the terminal: a cell is about twice as tall as it is wide, so
//! the pane is two columns per row and the picture is not stretched. The
//! report list takes the width that remains. A terminal of about 120 columns
//! and 40 rows shows the whole junction. Reports go to the socket
//! path shown in Diagnostics. Press `q` to leave.

use std::collections::VecDeque;
use std::io::{self, BufRead, BufReader};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, Paragraph};
use ratatui::{DefaultTerminal, Frame};
use single_track_train_junction::{
    display_report, path_for, path_uses_crossing, source, BypassId, Direction, MaybePath, SidingId,
    Train, TrainState, DISPLAY_SOCKET,
};

/// One place the board is showing. The socket names the train, destination,
/// and state. The board sets `step` to the stop it draws for that state.
/// The sample walk uses train N. S, E, and W use this same struct.
#[derive(Clone, Copy)]
struct Shown {
    train: Train,
    destination: Direction,
    state: TrainState,
    step: usize,
}

const GRID_WIDTH: u16 = 17;
const GRID_HEIGHT: u16 = 17;
const TRACK_LEN: usize = 7;
const SIDING_LEN: usize = 5;
const BYPASS_LEN: usize = 5;
const SEAT_LEN: usize = 3;
const TRACK_COLOR: Color = Color::DarkGray;
const SIDING_COLOR: Color = Color::Blue;
const BYPASS_COLOR: Color = Color::Red;

/// One logical cell stretched so the grid fills the junction pane.
struct Picture {
    origin: Rect,
    cell_w: u16,
    cell_h: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CellKind {
    Empty,
    Track,
    Siding,
    Bypass,
    Crossing,
    Label,
}

struct Ink {
    glyph: char,
    kind: CellKind,
}

const SOCKET_PATH: &str = DISPLAY_SOCKET;
const LOG_LIMIT: usize = 6;

/// Places visited so far. `SPEEDING` is recorded separately from the places.
struct Progress {
    train: Train,
    destination: Direction,
    places: Vec<String>,
    speeding: bool,
}

impl Progress {
    fn line(&self) -> String {
        let mut text = format!(
            "({:?} - going to -> {}) {}",
            self.train,
            letter_of_direction(self.destination),
            self.places.join(" => ")
        );
        if self.speeding {
            text.push_str(" (SPEEDING)");
        }
        text
    }
}

/// Trains currently on the board, plus the reports that put them there.
struct Board {
    trains: [Option<Shown>; 4],
    progress: [Option<Progress>; 4],
    log: std::collections::VecDeque<(usize, String)>,
    next_seq: usize,
    socket: String,
    note: String,
}

impl Board {
    fn new(socket: impl Into<String>) -> Self {
        Self {
            trains: [None; 4],
            progress: [None, None, None, None],
            log: std::collections::VecDeque::new(),
            next_seq: 0,
            socket: socket.into(),
            note: String::new(),
        }
    }

    /// Apply one socket line. A line that does not parse leaves every train
    /// where it already is.
    fn apply_line(&mut self, line: &str) {
        match parse_report(line) {
            Ok(mut shown) => {
                if matches!(shown.state, TrainState::IS_SPEEDING) {
                    shown.step = exit_step(self, shown);
                }
                self.record(shown);
                self.trains[train_slot(shown.train)] = Some(shown);
                self.log.push_back((self.next_seq, line.trim().to_string()));
                self.next_seq += 1;
                if self.log.len() > LOG_LIMIT {
                    self.log.pop_front();
                }
                self.note.clear();
            }
            Err(err) => self.note = err,
        }
    }

    fn record(&mut self, shown: Shown) {
        let slot = train_slot(shown.train);
        let progress = self.progress[slot].get_or_insert(Progress {
            train: shown.train,
            destination: shown.destination,
            places: Vec::new(),
            speeding: false,
        });
        if matches!(shown.state, TrainState::IS_SPEEDING) {
            if route_uses_crossing(shown.train, shown.destination)
                && !progress.places.iter().any(|place| place == "CROSSING")
            {
                progress.places.push("CROSSING".to_string());
            }
            progress.speeding = true;
        }
        let token = place_token(shown);
        if progress.places.last().map(String::as_str) != Some(token.as_str()) {
            progress.places.push(token);
        }
    }

    fn places(&self) -> Vec<Shown> {
        self.trains.iter().flatten().copied().collect()
    }
}

/// Arrival index beside that destination's label. The label itself stays put.
fn exit_step(board: &Board, shown: Shown) -> usize {
    if let Some(existing) = board.trains[train_slot(shown.train)] {
        if existing.state == TrainState::IS_SPEEDING && existing.destination == shown.destination {
            return existing.step;
        }
    }
    let occupied = board
        .trains
        .iter()
        .flatten()
        .filter(|other| {
            other.destination == shown.destination && matches!(other.state, TrainState::IS_SPEEDING)
        })
        .count();
    occupied.min(SEAT_LEN - 1)
}

fn route_uses_crossing(train: Train, destination: Direction) -> bool {
    match path_for(source(train), destination) {
        MaybePath::SomePath(path) => path_uses_crossing(path),
        MaybePath::NoPath => false,
    }
}

fn place_token(shown: Shown) -> String {
    match shown.state {
        TrainState::IS_APPROACHING => letter_of_direction(source(shown.train)).to_string(),
        TrainState::IS_IN_SIDING(id) => format!("{}-Siding", siding_letter(id)),
        TrainState::IS_IN_BYPASS(id) => format!("{}Bypass", bypass_name(id)),
        TrainState::IS_CROSSING => "CROSSING".to_string(),
        TrainState::IS_SPEEDING => letter_of_direction(shown.destination).to_string(),
    }
}

fn siding_letter(id: SidingId) -> char {
    match id {
        SidingId::N_SIDING => 'N',
        SidingId::S_SIDING => 'S',
        SidingId::E_SIDING => 'E',
        SidingId::W_SIDING => 'W',
    }
}

fn bypass_name(id: BypassId) -> &'static str {
    match id {
        BypassId::N_E => "N-E",
        BypassId::N_W => "N-W",
        BypassId::S_E => "S-E",
        BypassId::S_W => "S-W",
    }
}

fn train_slot(train: Train) -> usize {
    match train {
        Train::TrainN => 0,
        Train::TrainS => 1,
        Train::TrainE => 2,
        Train::TrainW => 3,
    }
}

/// `TrainN E IN_BYPASS N_E` — train, destination, state.
fn parse_report(line: &str) -> Result<Shown, String> {
    let mut parts = line.split_whitespace();
    let train = parse_train(parts.next().ok_or("report is empty")?)?;
    let destination = parse_direction(parts.next().ok_or("destination missing")?)?;
    let state_word = parts.next().ok_or("state missing")?;
    let state = match state_word {
        "APPROACHING" => TrainState::IS_APPROACHING,
        "IN_SIDING" => {
            TrainState::IS_IN_SIDING(parse_siding(parts.next().ok_or("siding missing")?)?)
        }
        "IN_BYPASS" => {
            TrainState::IS_IN_BYPASS(parse_bypass(parts.next().ok_or("bypass missing")?)?)
        }
        "IS_CROSSING" => TrainState::IS_CROSSING,
        "SPEEDING" => TrainState::IS_SPEEDING,
        other => return Err(format!("unknown state {other}")),
    };
    if parts.next().is_some() {
        return Err("report has extra fields".to_string());
    }
    if source(train) == destination {
        return Err("destination is the train's own approach".to_string());
    }
    Ok(Shown {
        train,
        destination,
        state,
        step: 0,
    })
}

fn parse_train(word: &str) -> Result<Train, String> {
    match word {
        "TrainN" => Ok(Train::TrainN),
        "TrainS" => Ok(Train::TrainS),
        "TrainE" => Ok(Train::TrainE),
        "TrainW" => Ok(Train::TrainW),
        other => Err(format!("unknown train {other}")),
    }
}

fn parse_direction(word: &str) -> Result<Direction, String> {
    match word {
        "N" => Ok(Direction::N),
        "E" => Ok(Direction::E),
        "S" => Ok(Direction::S),
        "W" => Ok(Direction::W),
        other => Err(format!("unknown direction {other}")),
    }
}

fn parse_siding(word: &str) -> Result<SidingId, String> {
    match word {
        "N_SIDING" => Ok(SidingId::N_SIDING),
        "S_SIDING" => Ok(SidingId::S_SIDING),
        "E_SIDING" => Ok(SidingId::E_SIDING),
        "W_SIDING" => Ok(SidingId::W_SIDING),
        other => Err(format!("unknown siding {other}")),
    }
}

fn parse_bypass(word: &str) -> Result<BypassId, String> {
    match word {
        "N_E" => Ok(BypassId::N_E),
        "N_W" => Ok(BypassId::N_W),
        "S_E" => Ok(BypassId::S_E),
        "S_W" => Ok(BypassId::S_W),
        other => Err(format!("unknown bypass {other}")),
    }
}

enum Feed {
    Report(String),
    Socket(String),
}

fn serve(path: &Path, tx: Sender<Feed>) {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        if let Err(err) = std::fs::create_dir_all(parent) {
            let _ = tx.send(Feed::Socket(format!("socket: {err}")));
            return;
        }
    }
    let _ = std::fs::remove_file(path);
    let listener = match UnixListener::bind(path) {
        Ok(listener) => listener,
        Err(err) => {
            let _ = tx.send(Feed::Socket(format!("socket: {err}")));
            return;
        }
    };
    for incoming in listener.incoming() {
        let Ok(stream) = incoming else {
            continue;
        };
        let tx = tx.clone();
        thread::spawn(move || read_reports(stream, tx));
    }
}

fn read_reports(stream: UnixStream, tx: Sender<Feed>) {
    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let Ok(line) = line else {
            break;
        };
        if tx.send(Feed::Report(line)).is_err() {
            break;
        }
    }
}

/// Cells of the piece this train is on, in the direction it travels.
/// The socket names the piece. The board walks these cells.
fn cells_for(train: Train, destination: Direction, state: TrainState) -> Vec<(u16, u16)> {
    let from = source(train);
    match state {
        TrainState::IS_IN_SIDING(id) => siding_walk(id),
        TrainState::IS_APPROACHING => toward_junction(from),
        TrainState::IS_IN_BYPASS(id) => bypass_walk(id, from),
        TrainState::IS_CROSSING => vec![CROSSING],
        TrainState::IS_SPEEDING => (0..SEAT_LEN)
            .map(|index| speeding_letter_cell(destination, index, SEAT_LEN))
            .collect(),
    }
}

fn cell(shown: Shown) -> (u16, u16) {
    let cells = cells_for(shown.train, shown.destination, shown.state);
    cells[shown.step.min(cells.len() - 1)]
}

fn north_track() -> Vec<(u16, u16)> {
    vec![(8, 1), (8, 2), (8, 3), (8, 4), (8, 5), (8, 6), (8, 7)]
}

fn south_track() -> Vec<(u16, u16)> {
    vec![(8, 9), (8, 10), (8, 11), (8, 12), (8, 13), (8, 14), (8, 15)]
}

fn west_track() -> Vec<(u16, u16)> {
    vec![(1, 8), (2, 8), (3, 8), (4, 8), (5, 8), (6, 8), (7, 8)]
}

fn east_track() -> Vec<(u16, u16)> {
    vec![(9, 8), (10, 8), (11, 8), (12, 8), (13, 8), (14, 8), (15, 8)]
}

const CROSSING: (u16, u16) = (8, 8);
const RING_NEAR: u16 = 5;
const RING_FAR: u16 = 11;

fn siding_walk(id: SidingId) -> Vec<(u16, u16)> {
    match id {
        SidingId::N_SIDING => vec![(9, 1), (10, 1), (10, 2), (10, 3), (9, 3)],
        SidingId::S_SIDING => vec![(9, 15), (10, 15), (10, 14), (10, 13), (9, 13)],
        SidingId::E_SIDING => vec![(15, 7), (15, 6), (14, 6), (13, 6), (13, 7)],
        SidingId::W_SIDING => vec![(1, 7), (1, 6), (2, 6), (3, 6), (3, 7)],
    }
}

fn toward_junction(direction: Direction) -> Vec<(u16, u16)> {
    match direction {
        Direction::N => north_track(),
        Direction::S => reversed(south_track()),
        Direction::E => reversed(east_track()),
        Direction::W => west_track(),
    }
}

/// The N, E, S, or W mark on the grid. A speeding train sits beside it.
fn compass_label(direction: Direction) -> (u16, u16) {
    match direction {
        Direction::N => (8, 0),
        Direction::S => (8, 16),
        Direction::E => (16, 8),
        Direction::W => (0, 8),
    }
}

/// Letter positions for a comma-separated list beside the label.
/// North and south keep one blank column after the letter.
/// East and west use the row above the label.
fn speeding_letter_cell(destination: Direction, index: usize, count: usize) -> (u16, u16) {
    let (x, y) = compass_label(destination);
    let count = count.max(1);
    let index = index.min(count - 1);
    let width = count * 2 - 1;
    let start = match destination {
        Direction::N | Direction::S => x + 2,
        Direction::W => 0,
        Direction::E => x + 1 - width as u16,
    };
    let row = match destination {
        Direction::N | Direction::S => y,
        Direction::E | Direction::W => y.saturating_sub(1),
    };
    (start + (index * 2) as u16, row)
}

fn speeding_trains(shown: &[Shown], destination: Direction) -> Vec<Train> {
    let mut group: Vec<&Shown> = shown
        .iter()
        .filter(|place| {
            matches!(place.state, TrainState::IS_SPEEDING) && place.destination == destination
        })
        .collect();
    group.sort_by_key(|place| place.step);
    group.into_iter().map(|place| place.train).collect()
}

fn spot(all: &[Shown], shown: Shown) -> (u16, u16) {
    if !matches!(shown.state, TrainState::IS_SPEEDING) {
        return cell(shown);
    }
    let trains = speeding_trains(all, shown.destination);
    let index = trains
        .iter()
        .position(|train| *train == shown.train)
        .unwrap_or(shown.step);
    speeding_letter_cell(shown.destination, index, trains.len().max(1))
}

fn bypass_walk(id: BypassId, from: Direction) -> Vec<(u16, u16)> {
    let cells = match id {
        BypassId::N_E => vec![(9, 5), (10, 5), (11, 5), (11, 6), (11, 7)],
        BypassId::N_W => vec![(7, 5), (6, 5), (5, 5), (5, 6), (5, 7)],
        BypassId::S_E => vec![(9, 11), (10, 11), (11, 11), (11, 10), (11, 9)],
        BypassId::S_W => vec![(7, 11), (6, 11), (5, 11), (5, 10), (5, 9)],
    };
    match from {
        Direction::E | Direction::W => reversed(cells),
        Direction::N | Direction::S => cells,
    }
}

fn reversed(mut cells: Vec<(u16, u16)>) -> Vec<(u16, u16)> {
    cells.reverse();
    cells
}

fn ink_at(x: u16, y: u16) -> Ink {
    if let Some(kind) = structure_kind(x, y) {
        return Ink {
            glyph: if kind == CellKind::Crossing {
                '▣'
            } else {
                ' '
            },
            kind,
        };
    }
    for direction in [Direction::N, Direction::E, Direction::S, Direction::W] {
        if compass_label(direction) == (x, y) {
            return Ink {
                glyph: letter_of_direction(direction),
                kind: CellKind::Label,
            };
        }
    }
    Ink {
        glyph: ' ',
        kind: CellKind::Empty,
    }
}

fn structure_kind(x: u16, y: u16) -> Option<CellKind> {
    let at = (x, y);
    if at == CROSSING {
        return Some(CellKind::Crossing);
    }
    if north_track().contains(&at)
        || south_track().contains(&at)
        || east_track().contains(&at)
        || west_track().contains(&at)
    {
        return Some(CellKind::Track);
    }
    if [
        SidingId::N_SIDING,
        SidingId::S_SIDING,
        SidingId::E_SIDING,
        SidingId::W_SIDING,
    ]
    .into_iter()
    .any(|id| siding_walk(id).contains(&at))
    {
        return Some(CellKind::Siding);
    }
    if [BypassId::N_E, BypassId::N_W, BypassId::S_E, BypassId::S_W]
        .into_iter()
        .any(|id| {
            bypass_walk(id, Direction::N).contains(&at)
                || bypass_walk(id, Direction::S).contains(&at)
        })
    {
        return Some(CellKind::Bypass);
    }
    None
}

fn letter(train: Train) -> char {
    match train {
        Train::TrainN => 'N',
        Train::TrainS => 'S',
        Train::TrainE => 'E',
        Train::TrainW => 'W',
    }
}

fn train_color(train: Train) -> Color {
    match train {
        Train::TrainN => Color::Yellow,
        Train::TrainS => Color::Cyan,
        Train::TrainE => Color::Green,
        Train::TrainW => Color::Magenta,
    }
}

fn describe(shown: Shown) -> String {
    let name = match shown.train {
        Train::TrainN => "TrainN",
        Train::TrainS => "TrainS",
        Train::TrainE => "TrainE",
        Train::TrainW => "TrainW",
    };
    match shown.state {
        TrainState::IS_APPROACHING => format!("{name} APPROACHING"),
        TrainState::IS_IN_SIDING(id) => format!("{name} IN_SIDING {id:?}"),
        TrainState::IS_IN_BYPASS(id) => format!("{name} IN_BYPASS {id:?}"),
        TrainState::IS_CROSSING => format!("{name} IS_CROSSING"),
        TrainState::IS_SPEEDING => format!("{name} SPEEDING"),
    }
}

const POLL: Duration = Duration::from_millis(100);
const DEFAULT_DELAY: Duration = Duration::from_secs(2);

/// How long the current picture stays before the next report is drawn.
struct Hold {
    delay: Duration,
    release_at: Instant,
}

impl Hold {
    fn starting(delay: Duration, now: Instant) -> Self {
        Self {
            delay,
            release_at: now,
        }
    }
}

fn main() -> io::Result<()> {
    let delay = match parse_delay(std::env::args().skip(1)) {
        Ok(delay) => delay,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    };
    ratatui::run(|terminal| run(terminal, delay))
}

fn run(terminal: &mut DefaultTerminal, delay: Duration) -> io::Result<()> {
    let (tx, rx) = mpsc::channel();
    let path = SOCKET_PATH.to_string();
    thread::spawn(move || serve(Path::new(&path), tx));
    let mut board = Board::new(SOCKET_PATH);
    let mut waiting = VecDeque::new();
    let mut hold = Hold::starting(delay, Instant::now());
    loop {
        take_due(&rx, &mut board, &mut waiting, &mut hold, Instant::now());
        terminal.draw(|frame| draw(frame, &board))?;
        if event::poll(POLL)? && quit(event::read()?) {
            return Ok(());
        }
    }
}

/// `--delay SECONDS`. No arguments means [`DEFAULT_DELAY`].
fn parse_delay<I>(args: I) -> Result<Duration, String>
where
    I: IntoIterator<Item = String>,
{
    let mut delay = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--delay" => {
                let value = args
                    .next()
                    .ok_or_else(|| usage("--delay needs a number of seconds"))?;
                let seconds: u64 = value.parse().map_err(|_| {
                    usage(&format!("delay is not a whole number of seconds: {value}"))
                })?;
                delay = Some(Duration::from_secs(seconds));
            }
            other => return Err(usage(&format!("unknown argument {other}"))),
        }
    }
    Ok(delay.unwrap_or(DEFAULT_DELAY))
}

fn usage(reason: &str) -> String {
    format!("{reason}\nusage: cargo run --bin displayboard -- --delay <seconds>")
}

fn take_reports(incoming: &Receiver<Feed>, board: &mut Board) {
    let mut waiting = VecDeque::new();
    let mut hold = Hold::starting(Duration::ZERO, Instant::now());
    take_due(incoming, board, &mut waiting, &mut hold, Instant::now());
}

/// Socket notes are applied at once. Each delay holds the picture, and the
/// next report is the only thing that moves a train. A zero delay draws every
/// report that is already waiting.
fn take_due(
    incoming: &Receiver<Feed>,
    board: &mut Board,
    waiting: &mut VecDeque<String>,
    hold: &mut Hold,
    now: Instant,
) {
    while let Ok(feed) = incoming.try_recv() {
        match feed {
            Feed::Report(line) => waiting.push_back(line),
            Feed::Socket(note) => board.note = note,
        }
    }
    if hold.delay.is_zero() {
        while let Some(line) = next_picture(board, waiting) {
            board.apply_line(&line);
        }
        return;
    }
    if now < hold.release_at {
        return;
    }
    if let Some(line) = next_picture(board, waiting) {
        board.apply_line(&line);
        hold.release_at = now + hold.delay;
    }
}

/// A through train can be reported `SPEEDING` without an `IS_CROSSING` line.
/// The picture stands on the crossing for one delay before that report.
fn next_picture(board: &Board, waiting: &mut VecDeque<String>) -> Option<String> {
    let line = waiting.front()?.clone();
    if let Some(crossing) = stand_on_crossing(board, &line) {
        return Some(crossing);
    }
    waiting.pop_front()
}

fn stand_on_crossing(board: &Board, line: &str) -> Option<String> {
    let shown = parse_report(line).ok()?;
    if !matches!(shown.state, TrainState::IS_SPEEDING) {
        return None;
    }
    if !route_uses_crossing(shown.train, shown.destination) {
        return None;
    }
    let slot = train_slot(shown.train);
    let already = board.progress[slot]
        .as_ref()
        .is_some_and(|progress| progress.places.iter().any(|place| place == "CROSSING"));
    if already {
        return None;
    }
    Some(format!(
        "{:?} {:?} IS_CROSSING",
        shown.train, shown.destination
    ))
}

fn quit(event: Event) -> bool {
    let Event::Key(key) = event else {
        return false;
    };
    key.kind == KeyEventKind::Press
        && (key.code == KeyCode::Char('q')
            || (key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL)))
}

/// A terminal cell is about twice as tall as it is wide. The junction pane
/// uses two columns per row so the picture looks square, and grows with the
/// screen until the report list would fall below [`FEED_COLUMNS`].
const GLYPH_TALL: u16 = 2;
const FEED_COLUMNS: u16 = 32;

fn panes(area: Rect) -> (Rect, Rect, Rect) {
    let [top, bottom] =
        Layout::vertical([Constraint::Percentage(75), Constraint::Percentage(25)]).areas(area);
    let feed_columns = if top.width > FEED_COLUMNS + GLYPH_TALL {
        FEED_COLUMNS
    } else {
        top.width / 4
    };
    let room = top.width.saturating_sub(feed_columns).max(1);
    let height = top.height.min(room / GLYPH_TALL).max(1);
    let width = height.saturating_mul(GLYPH_TALL).min(room).max(1);
    let junction = Rect::new(top.x, top.y + (top.height - height) / 2, width, height);
    let feed = Rect::new(
        top.x + width,
        top.y,
        top.width.saturating_sub(width),
        top.height,
    );
    (junction, feed, bottom)
}

fn junction_inner(area: Rect) -> Rect {
    let (junction, _, _) = panes(area);
    Block::bordered().inner(junction)
}

fn draw(frame: &mut Frame, board: &Board) {
    let (junction, feed, bottom) = panes(frame.area());
    render(frame, board, junction, feed, bottom);
}

fn render(frame: &mut Frame, board: &Board, tracks: Rect, feed: Rect, bottom: Rect) {
    draw_junction(frame, tracks, &board.places());
    draw_text(frame, feed, "UDS", &uds_feed(board));
    draw_text(frame, bottom, "Diagnostics", &diagnostics(board));
}

fn uds_feed(board: &Board) -> String {
    if board.log.is_empty() {
        return "waiting for a report".to_string();
    }
    board
        .log
        .iter()
        .map(|(seq, line)| format!("#{seq} {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn diagnostics(board: &Board) -> String {
    let mut lines = Vec::new();
    let reported: Vec<_> = board.progress.iter().flatten().collect();
    if reported.is_empty() {
        lines.push("no train reported".to_string());
    }
    for progress in reported {
        lines.push(progress.line());
    }
    lines.push(board.socket.clone());
    if !board.note.is_empty() {
        lines.push(board.note.clone());
    }
    lines.push("q quits".to_string());
    lines.join("\n")
}

fn letter_of_direction(direction: Direction) -> char {
    match direction {
        Direction::N => 'N',
        Direction::E => 'E',
        Direction::S => 'S',
        Direction::W => 'W',
    }
}

fn picture(inner: Rect) -> Option<Picture> {
    let cell_w = inner.width / GRID_WIDTH;
    let cell_h = inner.height / GRID_HEIGHT;
    if cell_w == 0 || cell_h == 0 {
        return None;
    }
    let width = cell_w * GRID_WIDTH;
    let height = cell_h * GRID_HEIGHT;
    Some(Picture {
        origin: Rect::new(
            inner.x + (inner.width - width) / 2,
            inner.y + (inner.height - height) / 2,
            width,
            height,
        ),
        cell_w,
        cell_h,
    })
}

fn draw_junction(frame: &mut Frame, area: Rect, shown: &[Shown]) {
    let block = Block::bordered().title("Junction");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let Some(picture) = picture(inner) else {
        let message = format!("need {GRID_WIDTH}x{GRID_HEIGHT}");
        write_at(frame, inner, &["too small", message.as_str()]);
        return;
    };
    for row in 0..GRID_HEIGHT {
        for column in 0..GRID_WIDTH {
            if let Some(kind) = structure_kind(column, row) {
                paint_brick(
                    frame,
                    &picture,
                    column,
                    row,
                    ' ',
                    Style::new().bg(piece_color(kind)),
                );
            }
        }
    }
    for direction in [Direction::N, Direction::E, Direction::S, Direction::W] {
        let (x, y) = compass_label(direction);
        paint_brick(
            frame,
            &picture,
            x,
            y,
            letter_of_direction(direction),
            ink_style(CellKind::Label),
        );
    }
    for place in shown {
        if matches!(place.state, TrainState::IS_SPEEDING) {
            continue;
        }
        let (column, row) = cell(*place);
        paint_brick(
            frame,
            &picture,
            column,
            row,
            letter(place.train),
            Style::new()
                .fg(opposite(train_color(place.train)))
                .bg(train_color(place.train)),
        );
    }
    for destination in [Direction::N, Direction::E, Direction::S, Direction::W] {
        paint_speeding(
            frame,
            &picture,
            destination,
            &speeding_trains(shown, destination),
        );
    }
}

fn piece_color(kind: CellKind) -> Color {
    match kind {
        CellKind::Siding => SIDING_COLOR,
        CellKind::Bypass => BYPASS_COLOR,
        CellKind::Track | CellKind::Crossing => TRACK_COLOR,
        CellKind::Label | CellKind::Empty => Color::Reset,
    }
}
fn opposite(fill: Color) -> Color {
    match fill {
        Color::Yellow | Color::Cyan | Color::White => Color::Black,
        _ => Color::White,
    }
}

fn ink_style(kind: CellKind) -> Style {
    match kind {
        CellKind::Label => Style::new().fg(Color::White).bg(Color::Reset),
        _ => Style::new().bg(Color::Reset),
    }
}

fn paint_speeding(frame: &mut Frame, picture: &Picture, destination: Direction, trains: &[Train]) {
    if trains.is_empty() {
        return;
    }
    for (index, train) in trains.iter().enumerate() {
        let (column, row) = speeding_letter_cell(destination, index, trains.len());
        paint_brick(
            frame,
            picture,
            column,
            row,
            letter(*train),
            Style::new().fg(train_color(*train)).bg(Color::Reset),
        );
        if index + 1 < trains.len() {
            let (comma_column, comma_row) = speeding_letter_cell(destination, index, trains.len());
            paint_brick(
                frame,
                picture,
                comma_column + 1,
                comma_row,
                ',',
                Style::new().fg(Color::White).bg(Color::Reset),
            );
        }
    }
}

fn paint_brick(
    frame: &mut Frame,
    picture: &Picture,
    column: u16,
    row: u16,
    body: char,
    style: Style,
) {
    let x0 = picture.origin.x + column * picture.cell_w;
    let y0 = picture.origin.y + row * picture.cell_h;
    let mark_x = picture.cell_w / 2;
    let mark_y = picture.cell_h / 2;
    for dy in 0..picture.cell_h {
        for dx in 0..picture.cell_w {
            let glyph = if dx == mark_x && dy == mark_y {
                body
            } else {
                ' '
            };
            put(frame, picture.origin, x0 + dx, y0 + dy, glyph, style);
        }
    }
}

fn put(frame: &mut Frame, area: Rect, x: u16, y: u16, glyph: char, style: Style) {
    if x >= area.right() || y >= area.bottom() {
        return;
    }
    frame.buffer_mut()[(x, y)].set_char(glyph).set_style(style);
}

fn draw_text(frame: &mut Frame, area: Rect, title: &str, body: &str) {
    let block = Block::bordered().title(title);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.width > 0 && inner.height > 0 {
        frame.render_widget(Paragraph::new(body), inner);
    }
}

fn write_at(frame: &mut Frame, area: Rect, lines: &[&str]) {
    let buffer = frame.buffer_mut();
    for (y, line) in lines.iter().enumerate() {
        if y as u16 >= area.height {
            break;
        }
        for (x, ch) in line.chars().enumerate() {
            if x as u16 >= area.width {
                break;
            }
            buffer[(area.x + x as u16, area.y + y as u16)].set_char(ch);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::os::unix::net::UnixStream;
    use std::sync::mpsc;
    use std::thread;
    use std::time::{Duration, Instant};

    use ratatui::backend::TestBackend;
    use ratatui::Terminal;

    use super::*;

    #[test]
    fn the_default_hold_is_two_seconds() {
        assert_eq!(parse_delay(std::iter::empty()), Ok(Duration::from_secs(2)));
    }

    #[test]
    fn delay_comes_from_the_command_line() {
        assert_eq!(
            parse_delay(["--delay".to_string(), "5".to_string()]),
            Ok(Duration::from_secs(5))
        );
        assert_eq!(
            parse_delay(["--delay".to_string(), "0".to_string()]),
            Ok(Duration::ZERO)
        );
    }

    #[test]
    fn a_delay_that_is_not_a_whole_number_is_rejected() {
        assert!(parse_delay(["--delay".to_string()]).is_err());
        assert!(parse_delay(["--delay".to_string(), "2.5".to_string()]).is_err());
        assert!(parse_delay(["--pause".to_string()]).is_err());
    }

    #[test]
    fn the_hold_shows_one_report_then_waits() {
        let (tx, rx) = mpsc::channel();
        tx.send(Feed::Report("TrainN E APPROACHING".to_string()))
            .unwrap();
        tx.send(Feed::Report("TrainN E IN_SIDING N_SIDING".to_string()))
            .unwrap();
        let mut board = Board::new(SOCKET_PATH);
        let mut waiting = VecDeque::new();
        let start = Instant::now();
        let mut hold = Hold::starting(Duration::from_secs(2), start);
        take_due(&rx, &mut board, &mut waiting, &mut hold, start);
        let approach = cells_for(Train::TrainN, Direction::E, TrainState::IS_APPROACHING);
        assert_eq!(
            cell(board.trains[0].expect("the first report is drawn")),
            approach[0]
        );
        take_due(
            &rx,
            &mut board,
            &mut waiting,
            &mut hold,
            start + Duration::from_secs(1),
        );
        assert_eq!(cell(board.trains[0].unwrap()), approach[0]);
        take_due(
            &rx,
            &mut board,
            &mut waiting,
            &mut hold,
            start + Duration::from_secs(2),
        );
        let siding = cells_for(
            Train::TrainN,
            Direction::E,
            TrainState::IS_IN_SIDING(SidingId::N_SIDING),
        );
        assert_eq!(cell(board.trains[0].unwrap()), siding[0]);
        assert_ne!(siding[0], approach[1]);
        assert_eq!(
            siding[0].0.abs_diff(approach[0].0) + siding[0].1.abs_diff(approach[0].1),
            1
        );
        assert_eq!(
            describe(board.trains[0].unwrap()),
            "TrainN IN_SIDING N_SIDING"
        );
        assert_eq!(
            cell(board.trains[0].unwrap()),
            cells_for(
                Train::TrainN,
                Direction::E,
                TrainState::IS_IN_SIDING(SidingId::N_SIDING)
            )[0]
        );
    }

    #[test]
    fn every_run_has_the_same_number_of_positions() {
        assert_eq!(north_track().len(), TRACK_LEN);
        assert_eq!(south_track().len(), north_track().len());
        assert_eq!(east_track().len(), north_track().len());
        assert_eq!(west_track().len(), north_track().len());
        let sidings = [
            siding_walk(SidingId::N_SIDING),
            siding_walk(SidingId::S_SIDING),
            siding_walk(SidingId::E_SIDING),
            siding_walk(SidingId::W_SIDING),
        ];
        assert!(sidings.iter().all(|cells| cells.len() == SIDING_LEN));
        let bypasses = [
            bypass_walk(BypassId::N_E, Direction::N),
            bypass_walk(BypassId::N_W, Direction::N),
            bypass_walk(BypassId::S_E, Direction::S),
            bypass_walk(BypassId::S_W, Direction::S),
        ];
        assert!(bypasses.iter().all(|cells| cells.len() == BYPASS_LEN));
        let mut seen = std::collections::BTreeSet::new();
        for cells in sidings.into_iter().chain(bypasses).chain([
            north_track(),
            south_track(),
            east_track(),
            west_track(),
        ]) {
            for (x, y) in cells {
                assert!(seen.insert((x, y)), "cell {x},{y} is used twice");
                assert_ne!(ink_at(x, y).kind, CellKind::Empty);
            }
        }
        assert!(seen.insert(CROSSING));
        assert_eq!(ink_at(CROSSING.0, CROSSING.1).glyph, '▣');
        assert_eq!(ink_at(0, 0).kind, CellKind::Empty);
        let (x, y) = screen_cell(120, 40, (0, 0));
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        terminal
            .draw(|frame| draw(frame, &Board::new(SOCKET_PATH)))
            .unwrap();
        let empty = &terminal.backend().buffer()[(x, y)];
        assert_eq!(empty.symbol(), " ");
        assert_eq!(empty.bg, Color::Reset);
        let inner = junction_inner(Rect::new(0, 0, 120, 40));
        let span = picture(inner).expect("picture");
        assert!(span.cell_w >= 1 && span.cell_h >= 1);
        let tall = picture(junction_inner(Rect::new(0, 0, 120, 80))).expect("tall picture");
        assert!(tall.cell_w > 1 && tall.cell_h > 1);
        assert!(inner.width - span.origin.width < GRID_WIDTH);
        assert!(inner.height - span.origin.height < GRID_HEIGHT);
        let (x, y) = screen_cell(120, 40, north_track()[0]);
        let track = &terminal.backend().buffer()[(x, y)];
        assert_eq!(track.symbol(), " ");
        assert_eq!(track.bg, TRACK_COLOR);
        let corner = (
            span.origin.x + north_track()[0].0 * span.cell_w,
            span.origin.y + north_track()[0].1 * span.cell_h,
        );
        assert_eq!(terminal.backend().buffer()[corner].bg, TRACK_COLOR);
        let siding = screen_cell(120, 40, siding_walk(SidingId::N_SIDING)[0]);
        assert_eq!(
            terminal.backend().buffer()[(siding.0, siding.1)].bg,
            SIDING_COLOR
        );
        let bypass = screen_cell(120, 40, bypass_walk(BypassId::N_E, Direction::N)[0]);
        assert_eq!(
            terminal.backend().buffer()[(bypass.0, bypass.1)].bg,
            BYPASS_COLOR
        );
        let other_arm = screen_cell(120, 40, bypass_walk(BypassId::N_E, Direction::N)[3]);
        assert_eq!(
            terminal.backend().buffer()[(other_arm.0, other_arm.1)].bg,
            BYPASS_COLOR
        );
        assert_eq!(screen_cell(120, 40, north_track()[1]).1 - y, span.cell_h);
        assert_eq!(
            screen_cell(120, 40, south_track()[1]).1 - screen_cell(120, 40, south_track()[0]).1,
            span.cell_h
        );
        assert_eq!(
            screen_cell(120, 40, east_track()[1]).0 - screen_cell(120, 40, east_track()[0]).0,
            span.cell_w
        );
        assert_eq!(
            screen_cell(120, 40, west_track()[1]).0 - screen_cell(120, 40, west_track()[0]).0,
            span.cell_w
        );
        let mut occupied = Board::new(SOCKET_PATH);
        occupied.apply_line("TrainN E APPROACHING");
        terminal.draw(|frame| draw(frame, &occupied)).unwrap();
        let on = &terminal.backend().buffer()[(x, y)];
        assert_eq!(on.symbol(), "N");
        assert_eq!(on.bg, Color::Yellow);
        occupied.apply_line("TrainN E IN_SIDING N_SIDING");
        terminal.draw(|frame| draw(frame, &occupied)).unwrap();
        let left = &terminal.backend().buffer()[(x, y)];
        assert_eq!(left.symbol(), " ");
        assert_eq!(left.bg, TRACK_COLOR);
        let parked = screen_cell(120, 40, north_track()[1]);
        assert_eq!(
            terminal.backend().buffer()[(parked.0, parked.1)].bg,
            TRACK_COLOR
        );
        let (side_x, side_y) = screen_cell(120, 40, siding_walk(SidingId::N_SIDING)[0]);
        let moved = &terminal.backend().buffer()[(side_x, side_y)];
        assert_eq!(moved.symbol(), "N");
        assert_eq!(moved.bg, Color::Yellow);
        let beside = speeding_letter_cell(Direction::E, 0, 1);
        let label = compass_label(Direction::E);
        assert_ne!(beside, label);
        assert_eq!(beside.0, label.0);
        assert_eq!(beside.1 + 1, label.1);
    }

    #[test]
    fn pieces_touch_the_tracks_they_leave() {
        let touches =
            |a: (u16, u16), b: (u16, u16)| -> bool { a.0.abs_diff(b.0) + a.1.abs_diff(b.1) == 1 };
        assert!(touches(
            siding_walk(SidingId::N_SIDING)[0],
            north_track()[0]
        ));
        assert!(touches(
            siding_walk(SidingId::S_SIDING)[0],
            south_track()[south_track().len() - 1]
        ));
        assert!(touches(
            siding_walk(SidingId::E_SIDING)[0],
            east_track()[east_track().len() - 1]
        ));
        assert!(touches(siding_walk(SidingId::W_SIDING)[0], west_track()[0]));
        for (siding, track) in [
            (siding_walk(SidingId::N_SIDING), north_track()),
            (siding_walk(SidingId::S_SIDING), south_track()),
            (siding_walk(SidingId::E_SIDING), east_track()),
            (siding_walk(SidingId::W_SIDING), west_track()),
        ] {
            let ends = [*siding.first().unwrap(), *siding.last().unwrap()];
            assert!(
                ends.iter()
                    .all(|end| track.iter().any(|cell| touches(*end, *cell))),
                "a siding joins its track at both ends"
            );
            assert!(
                closed_loop(&siding, &track),
                "a siding is a loop beside its track"
            );
        }
        let mut ring = std::collections::BTreeSet::new();
        for id in [BypassId::N_E, BypassId::N_W, BypassId::S_E, BypassId::S_W] {
            for cell in bypass_walk(id, Direction::N) {
                assert!(
                    ring.insert(cell),
                    "bypass cell {},{} is shared",
                    cell.0,
                    cell.1
                );
            }
        }
        for cell in [north_track(), south_track(), east_track(), west_track()]
            .into_iter()
            .flatten()
        {
            let on_ring = cell.0 == RING_NEAR
                || cell.0 == RING_FAR
                || cell.1 == RING_NEAR
                || cell.1 == RING_FAR;
            if on_ring {
                ring.insert(cell);
            }
        }
        for x in RING_NEAR..=RING_FAR {
            for y in RING_NEAR..=RING_FAR {
                let on_edge = x == RING_NEAR || x == RING_FAR || y == RING_NEAR || y == RING_FAR;
                assert_eq!(
                    ring.contains(&(x, y)),
                    on_edge,
                    "ring cell {x},{y} is a bypass or the track through it"
                );
            }
        }
        assert_eq!(ink_at(7, 7).kind, CellKind::Empty);
        assert!(touches(bypass_walk(BypassId::N_E, Direction::N)[0], (8, 5)));
        assert!(touches(bypass_walk(BypassId::N_W, Direction::N)[0], (8, 5)));
        assert!(touches(CROSSING, *north_track().last().unwrap()));
        assert!(touches(CROSSING, *south_track().first().unwrap()));
        assert!(touches(CROSSING, *west_track().last().unwrap()));
        assert!(touches(CROSSING, *east_track().first().unwrap()));
    }

    fn closed_loop(siding: &[(u16, u16)], track: &[(u16, u16)]) -> bool {
        let joints: Vec<(u16, u16)> = track
            .iter()
            .copied()
            .filter(|cell| {
                siding
                    .iter()
                    .any(|side| cell.0.abs_diff(side.0) + cell.1.abs_diff(side.1) == 1)
            })
            .collect();
        if joints.len() != 2 {
            return false;
        }
        let (a, b) = (joints[0], joints[1]);
        let mut body: Vec<(u16, u16)> = siding.to_vec();
        if a.0 == b.0 {
            for y in a.1.min(b.1)..=a.1.max(b.1) {
                body.push((a.0, y));
            }
        } else if a.1 == b.1 {
            for x in a.0.min(b.0)..=a.0.max(b.0) {
                body.push((x, a.1));
            }
        } else {
            return false;
        }
        let min_x = body.iter().map(|cell| cell.0).min().unwrap();
        let max_x = body.iter().map(|cell| cell.0).max().unwrap();
        let min_y = body.iter().map(|cell| cell.1).min().unwrap();
        let max_y = body.iter().map(|cell| cell.1).max().unwrap();
        if min_x == max_x || min_y == max_y {
            return false;
        }
        let mut edge = std::collections::BTreeSet::new();
        for x in min_x..=max_x {
            edge.insert((x, min_y));
            edge.insert((x, max_y));
        }
        for y in min_y..=max_y {
            edge.insert((min_x, y));
            edge.insert((max_x, y));
        }
        edge == body.iter().copied().collect()
    }

    fn screen(width: u16, height: u16) -> String {
        let board = Board::new(SOCKET_PATH);
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, &board)).unwrap();
        let buffer = terminal.backend().buffer().clone();
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol().chars().next().unwrap())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn the_frame_has_three_boxes() {
        let screen = screen(120, 40);
        assert!(screen.contains("Junction"));
        assert!(screen.contains("UDS"));
        assert!(screen.contains("Diagnostics"));
        assert!(screen.contains("N"));
        assert!(screen.contains("waiting for a report"));
        assert!(screen.contains(SOCKET_PATH));
        assert!(screen.contains("q quits"));
        assert!(screen.lines().next().unwrap().starts_with('┌'));
    }

    #[test]
    fn a_small_terminal_keeps_the_boxes_and_asks_for_room() {
        let screen = screen(48, 18);
        assert!(screen.contains("Junction"));
        assert!(screen.contains("UDS"));
        assert!(screen.contains("Diagnostics"));
        assert!(screen.contains(&format!("need {GRID_WIDTH}x{GRID_HEIGHT}")));
    }

    #[test]
    fn the_junction_pane_matches_the_screen() {
        let (pane, feed, _) = panes(Rect::new(0, 0, 120, 40));
        assert_eq!(pane.width, pane.height * GLYPH_TALL);
        assert!(feed.width >= FEED_COLUMNS);
        let (wide, wide_feed, _) = panes(Rect::new(0, 0, 200, 40));
        assert_eq!(wide.width, pane.width);
        assert_eq!(wide.height, pane.height);
        assert!(wide_feed.width > feed.width);
        let (tall, tall_feed, _) = panes(Rect::new(0, 0, 120, 80));
        assert_eq!(tall.width, tall.height * GLYPH_TALL);
        assert!(tall.height > pane.height);
        assert!(tall_feed.width >= FEED_COLUMNS);
        let drawn = picture(junction_inner(Rect::new(0, 0, 120, 80))).expect("picture");
        assert!(drawn.cell_w >= drawn.cell_h * GLYPH_TALL - 1);
        assert!(screen_cell(120, 80, CROSSING).1 > screen_cell(120, 40, CROSSING).1);
    }

    #[test]
    fn speeding_stands_beside_the_destination_label() {
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line("TrainN E IN_BYPASS N_E");
        let before = cell(board.trains[0].unwrap());
        board.apply_line("TrainN E SPEEDING");
        let shown = board.trains[0].unwrap();
        assert!(diagnostics(&board).contains("(SPEEDING)"));
        let placed = spot(&board.places(), shown);
        let label = compass_label(Direction::E);
        assert_ne!(placed, before);
        assert_ne!(placed, label);
        assert_eq!(placed, (label.0, label.1 - 1));
        assert_eq!(glyph(&board, label).0, "E");
        assert_eq!(glyph(&board, placed), ("N".to_string(), Color::Yellow));
    }

    #[test]
    fn diagnostics_grow_a_path_and_mark_speeding_at_the_end() {
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line("TrainN E APPROACHING");
        assert_eq!(
            diagnostics(&board).lines().next().unwrap(),
            "(TrainN - going to -> E) N"
        );
        board.apply_line("TrainN E IN_SIDING N_SIDING");
        board.apply_line("TrainN E IN_BYPASS N_E");
        board.apply_line("TrainN E SPEEDING");
        assert_eq!(
            diagnostics(&board).lines().next().unwrap(),
            "(TrainN - going to -> E) N => N-Siding => N-EBypass => E (SPEEDING)"
        );
    }

    #[test]
    fn diagnostics_include_crossing_when_the_path_uses_it() {
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line("TrainS N APPROACHING");
        board.apply_line("TrainS N IS_CROSSING");
        board.apply_line("TrainS N SPEEDING");
        assert_eq!(
            diagnostics(&board).lines().next().unwrap(),
            "(TrainS - going to -> N) S => CROSSING => N (SPEEDING)"
        );

        let mut jumped = Board::new(SOCKET_PATH);
        jumped.apply_line("TrainE W APPROACHING");
        jumped.apply_line("TrainE W SPEEDING");
        assert_eq!(
            diagnostics(&jumped).lines().next().unwrap(),
            "(TrainE - going to -> W) E => CROSSING => W (SPEEDING)"
        );
    }

    #[test]
    fn a_through_train_stands_on_the_crossing_before_speeding() {
        let (tx, rx) = mpsc::channel();
        tx.send(Feed::Report("TrainS N APPROACHING".to_string()))
            .unwrap();
        tx.send(Feed::Report("TrainS N SPEEDING".to_string()))
            .unwrap();
        let mut board = Board::new(SOCKET_PATH);
        let mut waiting = VecDeque::new();
        let start = Instant::now();
        let mut hold = Hold::starting(Duration::from_secs(2), start);
        take_due(&rx, &mut board, &mut waiting, &mut hold, start);
        assert_eq!(describe(board.trains[1].unwrap()), "TrainS APPROACHING");
        take_due(
            &rx,
            &mut board,
            &mut waiting,
            &mut hold,
            start + Duration::from_secs(2),
        );
        assert_eq!(describe(board.trains[1].unwrap()), "TrainS IS_CROSSING");
        assert_eq!(cell(board.trains[1].unwrap()), CROSSING);
        take_due(
            &rx,
            &mut board,
            &mut waiting,
            &mut hold,
            start + Duration::from_secs(4),
        );
        assert_eq!(describe(board.trains[1].unwrap()), "TrainS SPEEDING");
        assert_ne!(cell(board.trains[1].unwrap()), CROSSING);
    }

    #[test]
    fn finished_trains_are_comma_separated_beside_the_label() {
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line("TrainS N SPEEDING");
        board.apply_line("TrainW N SPEEDING");
        let south = board.trains[1].unwrap();
        let west = board.trains[3].unwrap();
        let label = compass_label(Direction::N);
        let places = board.places();
        assert_eq!(glyph(&board, (label.0 + 1, label.1)).0, " ");
        assert_eq!(spot(&places, south), (label.0 + 2, label.1));
        assert_eq!(spot(&places, west), (label.0 + 4, label.1));
        assert_eq!(glyph(&board, label).0, "N");
        assert_eq!(glyph(&board, (label.0 + 3, label.1)).0, ",");
        assert_eq!(
            glyph(&board, spot(&places, south)),
            ("S".to_string(), Color::Cyan)
        );
        assert_eq!(
            glyph(&board, spot(&places, west)),
            ("W".to_string(), Color::Magenta)
        );
    }

    #[test]
    fn south_keeps_a_blank_column_before_its_trains() {
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line("TrainN S SPEEDING");
        board.apply_line("TrainW S SPEEDING");
        let north = board.trains[0].unwrap();
        let west = board.trains[3].unwrap();
        let label = compass_label(Direction::S);
        let places = board.places();
        assert_eq!(glyph(&board, (label.0 + 1, label.1)).0, " ");
        assert_eq!(spot(&places, north), (label.0 + 2, label.1));
        assert_eq!(spot(&places, west), (label.0 + 4, label.1));
        assert_eq!(glyph(&board, (label.0 + 3, label.1)).0, ",");
    }

    #[test]
    fn a_library_report_places_the_train() {
        let line = display_report(
            Train::TrainN,
            Direction::E,
            TrainState::IS_IN_BYPASS(BypassId::N_E),
        );
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line(&line);
        assert!(board.note.is_empty(), "{}", board.note);
        let shown = board.trains[0].expect("the report named TrainN");
        assert_eq!(describe(shown), "TrainN IN_BYPASS N_E");
        assert_eq!(
            cell(shown),
            cells_for(Train::TrainN, Direction::E, shown.state)[0]
        );
    }

    #[test]
    fn a_train_moves_only_when_a_report_says_so() {
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line("TrainN E IN_BYPASS N_E");
        let held = board.trains[0].unwrap();
        board.apply_line("this is not a report");
        assert_eq!(cell(board.trains[0].unwrap()), cell(held));
        board.apply_line("TrainN E IN_BYPASS N_E");
        assert_eq!(cell(board.trains[0].unwrap()), cell(held));

        board.apply_line("TrainN E IN_SIDING N_SIDING");
        let in_siding = cell(board.trains[0].unwrap());
        assert_ne!(in_siding, cell(held));
        board.apply_line("TrainN E IN_SIDING N_SIDING");
        assert_eq!(cell(board.trains[0].unwrap()), in_siding);
        let leaving = cell(board.trains[0].unwrap());
        board.apply_line("TrainN E APPROACHING");
        assert_ne!(cell(board.trains[0].unwrap()), leaving);

        board.apply_line("TrainN S IS_CROSSING");
        let crossing = cell(board.trains[0].unwrap());
        board.apply_line("TrainN S IS_CROSSING");
        assert_eq!(cell(board.trains[0].unwrap()), crossing);

        let north = cell(board.trains[0].unwrap());
        board.apply_line("TrainS W IN_BYPASS S_W");
        assert_eq!(cell(board.trains[0].unwrap()), north);
        assert_ne!(cell(board.trains[1].unwrap()), north);
    }

    #[test]
    fn a_socket_report_is_the_only_move() {
        let path = Path::new("tmp").join(format!(
            "quint-junction-display-{}.sock",
            std::process::id()
        ));
        let (tx, rx) = mpsc::channel();
        let bound = path.clone();
        thread::spawn(move || serve(&bound, tx));
        let mut stream = None;
        for _ in 0..50 {
            if let Ok(connected) = UnixStream::connect(&path) {
                stream = Some(connected);
                break;
            }
            thread::sleep(Duration::from_millis(20));
        }
        let mut stream = stream.expect("the display socket accepts a report");
        writeln!(stream, "TrainN E IN_BYPASS N_E").unwrap();
        let Feed::Report(line) = rx.recv_timeout(Duration::from_secs(2)).unwrap() else {
            panic!("the listener sent a status line");
        };
        let mut board = Board::new(SOCKET_PATH);
        board.apply_line(&line);
        let stayed = cell(board.trains[0].unwrap());
        take_reports(&rx, &mut board);
        assert_eq!(cell(board.trains[0].unwrap()), stayed);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn every_train_uses_the_same_placement() {
        use single_track_train_junction::{
            bypass_between, legal_destinations, own_siding, MaybeBypass, TRAINS,
        };

        for train in TRAINS {
            for destination in legal_destinations(train) {
                let state = match bypass_between(source(train), destination) {
                    MaybeBypass::SomeBypass(id) => TrainState::IS_IN_BYPASS(id),
                    MaybeBypass::NoBypass => TrainState::IS_CROSSING,
                };
                let stages = [
                    TrainState::IS_IN_SIDING(own_siding(train)),
                    TrainState::IS_APPROACHING,
                    state,
                    TrainState::IS_SPEEDING,
                ];
                let mut seen = std::collections::BTreeSet::new();
                for stage in stages {
                    let cells = cells_for(train, destination, stage);
                    let expected = match stage {
                        TrainState::IS_IN_SIDING(_) => SIDING_LEN,
                        TrainState::IS_APPROACHING => TRACK_LEN,
                        TrainState::IS_IN_BYPASS(_) => BYPASS_LEN,
                        TrainState::IS_CROSSING => 1,
                        TrainState::IS_SPEEDING => SEAT_LEN,
                    };
                    assert_eq!(cells.len(), expected);
                    for (x, y) in cells {
                        assert!(
                            seen.insert((x, y)),
                            "{train:?} to {destination:?} reuses {x},{y}"
                        );
                        assert!(x < GRID_WIDTH && y < GRID_HEIGHT);
                        if matches!(stage, TrainState::IS_SPEEDING) {
                            assert_eq!(ink_at(x, y).kind, CellKind::Empty);
                        } else {
                            assert_ne!(ink_at(x, y).kind, CellKind::Empty);
                        }
                    }
                }
            }
        }

        let mut board = Board::new(SOCKET_PATH);
        board.apply_line("TrainN E IN_SIDING N_SIDING");
        board.apply_line("TrainS E IN_SIDING S_SIDING");
        board.apply_line("TrainE N IN_SIDING E_SIDING");
        board.apply_line("TrainW S IN_SIDING W_SIDING");
        let placed = board.places();
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        terminal.draw(|frame| draw(frame, &board)).unwrap();
        let buffer = terminal.backend().buffer().clone();
        for place in placed {
            let found = (0..40).any(|y| {
                (0..120).any(|x| {
                    let cell = &buffer[(x, y)];
                    cell.symbol() == letter(place.train).to_string()
                        && cell.bg == train_color(place.train)
                })
            });
            assert!(found, "{:?} is painted", place.train);
        }
    }

    fn glyph(board: &Board, schematic: (u16, u16)) -> (String, Color) {
        let (x, y) = screen_cell(120, 40, schematic);
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        terminal.draw(|frame| draw(frame, board)).unwrap();
        let cell = &terminal.backend().buffer()[(x, y)];
        (cell.symbol().to_string(), cell.fg)
    }

    fn screen_cell(width: u16, height: u16, schematic: (u16, u16)) -> (u16, u16) {
        let drawn = picture(junction_inner(Rect::new(0, 0, width, height))).expect("picture");
        (
            drawn.origin.x + schematic.0 * drawn.cell_w + drawn.cell_w / 2,
            drawn.origin.y + schematic.1 * drawn.cell_h + drawn.cell_h / 2,
        )
    }
}

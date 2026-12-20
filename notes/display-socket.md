# What the display board expects on the socket

The board listens on `tmp/quint-junction-display.sock`, relative to the process working directory. Both programs must be started from the same directory. The board creates `tmp` when it starts.

One Unix connection may carry the whole run. Each report is one UTF-8 line ending in a newline. The board applies lines in arrival order. A train moves only when a line about that train parses. Until the next valid line for that train, the glyph stays where the last line put it. A line that does not parse is shown in Diagnostics and moves nobody.

The socket carries junction facts: which train, where it is going, and the state it occupies. A cell is a stop on the drawing. The junction has no such stop, so the junction application does not emit a cell id. The board chooses the drawn stop when it paints the state.

## Line form

Fields are separated by whitespace. There is no cell field and no extra field.

```text
TrainN E APPROACHING
TrainN E IN_SIDING N_SIDING
TrainN E IN_BYPASS N_E
TrainN S IS_CROSSING
TrainN E SPEEDING
```

| Field | Words the board accepts |
| --- | --- |
| Train | `TrainN`, `TrainS`, `TrainE`, `TrainW` |
| Destination | `N`, `E`, `S`, `W` |
| State | `APPROACHING`, `IN_SIDING` plus a siding id, `IN_BYPASS` plus a bypass id, `IS_CROSSING`, `SPEEDING` |

Siding ids: `N_SIDING`, `S_SIDING`, `E_SIDING`, `W_SIDING`.

Bypass ids: `N_E`, `N_W`, `S_E`, `S_W`.

`APPROACHING`, `IS_CROSSING`, and `SPEEDING` carry no id. `IN_SIDING` and `IN_BYPASS` carry the id as the next word.

The destination must not be that train's own source. `TrainN N APPROACHING` is rejected.

## What each field means

**Train.** Which glyph moves. The other three stay.

**Destination.** Where this passage is going. Every line for one train carries the same destination. The board remembers the destination from the first accepted line for that train and uses the latest line's destination for the picture.

**State.** The piece the train occupies now. One line names that piece. It does not name a position along the piece.

## Content that matches the junction

Send a line only when that train's state has changed. A frame that reprints the other trains adds nothing for them.

Send the opening state. The board is empty until the first line, so each train's first report is its initial state, normally:

```text
TrainN E APPROACHING
```

After that, one line per real state change for that train, in the order the junction made the changes. Lines of different trains are interleaved in that same order.

The state named by the line is a state the junction actually occupies:

- `IN_SIDING` names that train's own siding: TrainN `N_SIDING`, TrainE `E_SIDING`, TrainS `S_SIDING`, TrainW `W_SIDING`.
- `IN_BYPASS` names the bypass of this source and destination: N–E and E–N are `N_E`, N–W and W–N are `N_W`, S–E and E–S are `S_E`, S–W and W–S are `S_W`.
- `IS_CROSSING` is only for an opposite pair, and only while the train is in the crossing. A corner route has no crossing line.
- `SPEEDING` means the train has left the coordination area toward its destination.

An approaching train does not stay in `APPROACHING` once its action runs. The specification sends it to its own siding when some other train's destination is this train's source (`another_train_going_to_its_source`). Where this train is going does not decide that. Where the other trains are going does. Destinations are fixed at the start and are not cleared when a train has already passed, so the siding grant stays required for the whole run.

On seed 3 the destinations are N→E, S→N, E→W, W→N:

- N, E, and W each have another train coming to their source, so their first change is their own siding. E goes to `E_SIDING` because N is going to E. W going to N is why N yields, not why E would stay approaching.
- Nobody is going to S, so S stays `APPROACHING` until it can take `CROSSING`.

From the siding, the next change is the bypass of a corner path, or `IS_CROSSING` for an opposite path. A through train whose source is nobody's destination skips the siding and is reported `IS_CROSSING` on its first change, holding its source principal and `CROSSING`. A second through train stays `APPROACHING` until that holder releases `CROSSING`.

`SPEEDING` is the end of the run for that train. On that line the board places the glyph beside the destination letter, not on a track cell. The first `SPEEDING` toward a letter is the first name in the list; the next `SPEEDING` toward the same letter is the next name. North and south leave one blank column after the letter. The list is comma-separated.

## Two passages

Corner, N to E, when the train is sent to its siding and then takes the bypass:

```text
TrainN E APPROACHING
TrainN E IN_SIDING N_SIDING
TrainN E IN_BYPASS N_E
TrainN E SPEEDING
```

The diagnostics row grows as those lines arrive:

```text
(TrainN - going to -> E) N => N-Siding => N-EBypass => E (SPEEDING)
```

Through, E to W, when nobody's destination is E, so the train enters the crossing from the approach:

```text
TrainE W APPROACHING
TrainE W IS_CROSSING
TrainE W SPEEDING
```

When some other train is going to E, the same passage inserts the siding before the crossing:

```text
TrainE W APPROACHING
TrainE W IN_SIDING E_SIDING
TrainE W IS_CROSSING
TrainE W SPEEDING
```

```text
(TrainE - going to -> W) E => CROSSING => W (SPEEDING)
```

A through train, from the approach or from its siding, is reported `IS_CROSSING` while it holds `CROSSING`. The next report is `SPEEDING`, after that resource is released.

## What the board builds and the socket should not send

- The cell along a piece. Each principal track has the same number of cells. Each siding is one cell beside its own arm, one cell in from the tip. The four bypasses are one rectangle around the crossing, each arm passing through the middle of one side, and each bypass has the same number of cells. The crossing is one cell. Tracks, sidings, and bypasses are drawn in different colours. The junction does not number those cells. A train stays on the cell of its latest report until the next report names that train. `APPROACHING` is the tip of the arm. The next report moves the train onto the siding cell one cell in from that tip, or ahead onto a bypass or the crossing. Leaving the siding moves the train off that cell.
- The diagnostics row: `(TrainN - going to -> E)` plus the places so far, joined by ` => `, and ` (SPEEDING)` only after a `SPEEDING` line.
- Place names: the source letter, `N-Siding`, `N-EBypass`, `CROSSING`, the destination letter.
- The seat beside N, E, S, or W, the blank column after N and S, and the commas between trains that share a destination.
- Train colour.

Repeating a state does not extend the diagnostics row. The train stays where the latest report put it. The cell it leaves is drawn again in that piece's colour.

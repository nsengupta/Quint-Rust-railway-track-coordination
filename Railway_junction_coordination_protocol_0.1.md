<!--
Copyright 2026 Nirmalya Sengupta

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
-->

Author: Nirmalya Sengupta

# Railway Junction Coordination Protocol

**Status:** Draft for Railway Technician review
**Purpose:** Plain-language statement of the railway's physical
constraints, operating assumptions, and required coordination
behaviour.
**Audience:** Railway operations / requirements review.

This document describes what the railway coordination system is required
to ensure. It does not prescribe a controller algorithm, a scheduling
mechanism, a Quint model, or a Rust implementation.

------------------------------------------------------------------------

## 1. Railway layout

The junction has four named approaches: **N**, **E**, **S**, and **W**.

There are two principal single-line tracks:

-   **NS** --- the bidirectional track connecting N and S.
-   **EW** --- the bidirectional track connecting E and W.

Each principal track is a single line shared by trains travelling in
either direction. In particular, trains N and S use the same NS track;
trains E and W use the same EW track.

There are four bypasses connecting adjacent approaches:

-   **N--E**
-   **E--S**
-   **S--W**
-   **W--N**

Each bypass is a separate single-track route and is usable in either
direction. A bypass avoids **CROSSING** entirely.

The principal tracks NS and EW intersect at **CROSSING**. CROSSING is a
separate, exclusive resource: at most one train may occupy it at a time.

Each approach has its own dedicated siding:

-   **N-Siding**
-   **E-Siding**
-   **S-Siding**
-   **W-Siding**

A siding is associated only with its own approach. A train entering a
siding leaves it by rejoining that same approach's principal track; it
cannot leave a siding directly onto another track or bypass.

------------------------------------------------------------------------

## 2. Trains, arrival, and destinations

There are four possible trains, identified by their approach directions:
**N**, **E**, **S**, and **W**.

Any of these trains may approach independently. A situation may contain
any subset of the four trains, including no approaching train or just
one approaching train. The protocol does not require all four trains to
be present.

A train comes under the coordination software's control as soon as it
approaches the junction. At that point it is considered to be
**WAITING** for its next movement instruction.

Each train's destination is declared when it approaches the junction.
Its destination never changes during its passage through the
coordination area, including while it is waiting in a siding or on a
bypass.

A train cannot reverse direction.

------------------------------------------------------------------------

## 3. Route selection

A train's declared destination determines its route:

-   If its destination is the opposite approach, it travels along the
    corresponding principal track and through CROSSING.
-   If its destination is an adjacent approach, it uses the
    corresponding bypass and does not enter CROSSING.

This rule applies in both directions on NS and EW and in both directions
on every bypass.

A train's route is therefore fixed by its origin and declared
destination. Entering a siding does not change that route or
destination; it only postpones the train's progress.

------------------------------------------------------------------------

## 4. Siding operation

The coordination software may instruct an approaching train either to
proceed on its route or to enter its own siding.

A train may enter only its own siding. Each siding can accommodate at
most one train at a time.

A train in a siding may wait there until the coordination software
determines that it can resume its journey safely and fairly.

When a train leaves its siding, it must rejoin its own principal track.
It cannot move directly from the siding to a bypass.

The permitted sequence for a train that leaves a siding and then takes a
bypass is:

**Siding → its own principal track → bypass → destination principal
track → SPEEDING**

For a train whose route goes straight through the junction, the train
leaves its siding and proceeds onto its principal track and through
CROSSING as one authorised movement, subject to the availability
conditions in Section 6.

------------------------------------------------------------------------

## 5. Waiting and movement

A train initially approaches in the **WAITING** condition, under the
control of the coordination software.

A train may wait: - at its initial approach position, before it has
begun its next movement; - in its own siding; or - on a bypass.

Once a train has left its initial approach position to move towards a
siding or bypass, it must not stop or wait on a principal track.

A train waiting on a bypass occupies that bypass, but does not occupy or
reserve its destination principal track. The destination principal track
remains available to another train until the bypass train is permitted
to enter it.

A train cannot wait inside CROSSING. A train may enter CROSSING only
when CROSSING is free and the train is moving through it.

**MOVING** describes a train's activity while it proceeds along its
authorised route. **WAITING** describes a train that is awaiting
permission or a safe opportunity to make its next movement. **SPEEDING**
is the terminal condition described in Section 7.

------------------------------------------------------------------------

## 6. Exclusive occupancy and movement restrictions

All lines in the junction layout are single-track. Each principal track,
bypass, and siding can be occupied by at most one train at a time.
CROSSING can also be occupied by at most one train at a time.

A train may enter a principal track, bypass, siding, or CROSSING only
when the relevant resource is available and the movement is safe.

### 6.1 Principal tracks

NS and EW are bidirectional single tracks. Trains travelling in opposite
directions use the same physical track and cannot occupy it at the same
time.

A train using a principal track must have exclusive access to that track
for its movement. A train cannot enter an occupied principal track,
whether it arrives from an approach, a siding, or a bypass.

Once a train has entered its destination principal track after a bypass,
it proceeds directly towards SPEEDING. It cannot stop or wait on that
principal track.

### 6.2 Bypasses

Each bypass is a single-track resource and can hold at most one train at
a time.

A train may use a bypass while another train occupies CROSSING. CROSSING
occupancy by itself does not prevent a bypass movement.

However, a bypass train may enter its destination principal track only
when that track is free. If the destination track is occupied, the train
remains waiting on the bypass. It must not enter the occupied track or
wait on the principal track.

Once a train leaves a bypass and enters its destination principal track,
it proceeds directly towards SPEEDING.

### 6.3 CROSSING

A train whose route is between opposite approaches must use CROSSING. It
may leave its siding and begin that movement only when both its required
principal track and CROSSING are free.

A train on a route through a bypass never occupies CROSSING.

CROSSING remains occupied by a train until that train reaches SPEEDING.
It is not released merely because the train has physically passed the
centre of the intersection.

### 6.4 Compatible movements

Movements may proceed concurrently when they use different exclusive
resources and do not otherwise conflict.

In particular, a bypass movement may take place while another train
occupies CROSSING, provided the bypass is available and the destination
principal track is not occupied by another train.

No concurrency is permitted when it would cause two trains to occupy the
same single-track resource or CROSSING at the same time.

------------------------------------------------------------------------

## 7. Completion of a train's journey

When a train reaches **SPEEDING**, it has completed its passage through
the coordination area.

SPEEDING is the terminal condition for every train that has approached
the junction. On reaching SPEEDING:

-   the train is considered to have left the coordination area;
-   it releases every resource it occupied, including its principal
    track, bypass, siding, and/or CROSSING as applicable; and
-   the coordination software relinquishes control of that train.

For a train travelling through CROSSING, reaching SPEEDING releases
CROSSING. The same completion point releases the principal track
occupied by the train.

------------------------------------------------------------------------

## 8. Safety requirements

The coordination software must never permit a movement that violates the
physical and occupancy restrictions described in this protocol. In
particular:

1.  No two trains may occupy the same principal track at the same time.
2.  No two trains may occupy the same bypass at the same time.
3.  No two trains may occupy the same siding at the same time.
4.  No two trains may occupy CROSSING at the same time.
5.  A train must not enter a resource that is occupied by another train.
6.  A train must not wait on a principal track after it has begun moving
    from its approach position towards a siding or bypass.
7.  A train must not wait inside CROSSING.
8.  A train using a bypass must not enter its destination principal
    track until that track is free.
9.  A train using a route through CROSSING must not begin that movement
    until both its required principal track and CROSSING are free.
10. A train must follow the route determined by its declared origin and
    destination. It must not reverse or change destination.
11. A bypass movement must not be treated as a movement through
    CROSSING.
12. CROSSING and the relevant principal track remain occupied by a train
    on a crossing route until it reaches SPEEDING.

Safety must not be sacrificed to improve throughput or reduce waiting
time.

------------------------------------------------------------------------

## 9. Fairness and progress

The coordination software must provide **fair access to contested
resources**, including the single-track resources required by competing
train movements.

A train that remains eligible to proceed must not be postponed
indefinitely while other trains continue to receive opportunities to
move.

Fairness does not override safety. A train may proceed only when all
resources required for its next movement are available and the movement
is safe.

This protocol states the fairness requirement but does not prescribe the
algorithm or mechanism used to achieve it. It also does not specify a
numerical maximum waiting time.

------------------------------------------------------------------------

## 10. Operating assumptions and scope

The following are assumptions of this protocol:

1.  **Fixed train population:** The set of possible trains is N, E, S,
    and W. A particular operation may involve any subset of these
    trains.
2.  **No approach queues:** Two successive trains do not approach on the
    same approach. There is no queue of trains waiting behind another
    train on an approach.
3.  **Single-track lines:** Every line in the layout is single-track and
    can accommodate at most one train at a time.
4.  **Siding capacity:** Each siding can accommodate at most one train
    at a time.
5.  **Train length and siding clearance:** A train fits entirely inside
    its own siding. Once it has entered the siding, its entire length is
    inside it and it causes no obstruction to the principal track.
6.  **Complete transfer:** For the purposes of this protocol, a train
    entering or leaving a siding is treated as occupying either the
    siding or the principal track, not as partially occupying both.
7.  **No reversal:** A train never reverses direction.
8.  **No failures:** Trains do not suffer mechanical failures during
    their passage through the coordination area.
9.  **Finite movement:** Once a train is permitted to make a movement,
    it completes that movement in finite time.
10. **Resource availability:** No track, bypass, siding, or CROSSING
    becomes permanently unavailable during the operation.

These assumptions define the operating conditions covered by this
protocol. If any of them is relaxed, the requirements may need to be
revisited.

------------------------------------------------------------------------

## 11. Boundary between requirements and implementation

This protocol defines the railway's operational requirements, safety
restrictions, fairness requirement, and operating assumptions.

It does not prescribe:

-   how the coordination software represents trains, locations, or
    resource occupancy;
-   how the software chooses which eligible train moves next;
-   a particular queueing, priority, or scheduling algorithm;
-   how fairness is expressed or checked in a formal model;
-   how the software is structured or implemented; or
-   which programming language, testing framework, or user interface is
    used.

Those are matters for subsequent modelling, design, implementation, and
verification. They must remain consistent with this protocol.

// Copyright 2026 Nirmalya Sengupta
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Modules live under `src/lib` and are reached from this file with `path`.

#[path = "lib/junction_participants/mod.rs"]
mod junction_participants;

#[path = "lib/scheduler.rs"]
mod scheduler;

#[path = "lib/display_feed.rs"]
mod display_feed;

pub use display_feed::{display_report, display_reports, DISPLAY_SOCKET};
pub use junction_participants::*;
pub use scheduler::{
    all_speeding, RoundRobin, RunTrace, ScheduleStep, ScheduledJunction, Scheduler,
};

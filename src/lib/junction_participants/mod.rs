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

mod actions;
mod direction;
mod path;
mod resource;
mod state;
mod train;

pub use actions::ActionDisabled;
pub use direction::Direction;
pub use path::{
    all_paths, bypass_between, bypass_of, opposite, path, path_for, path_uses_crossing,
    paths_contend, resources_of, MaybeBypass, MaybePath, Path,
};
pub use resource::{
    bypasses_attached_to, pair_contains, principal_track, BypassId, BypassPair, MaybeOccupiedBy,
    RailResource, SidingId, TrackId, BYPASS_IDS,
};
pub use state::{Destinations, IllegalDestination, Junction, Occupancy, TrainState, TrainStates};
pub use train::{
    destination_is_legal, legal_destinations, own_siding, source, Destination, Train, TRAINS,
};

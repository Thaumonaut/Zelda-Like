//! Global game state and events.

use bevy::prelude::*;
use bevy::utils::HashMap;

#[derive(Resource, Default)]
pub struct Reactions {
    pub plates_active: u32,
    /// Plates required to win — set to the stone count for the current puzzle.
    pub plates_total: u32,
}

#[derive(Resource, Default)]
pub struct GameState {
    pub won: bool,
    pub victory_spawned: bool,
    pub reset_count: u32,
    pub last_seed: u64,
    /// Name of the hand-authored gate the current puzzle was stamped from.
    pub last_gate_name: &'static str,
    pub last_goal_count: u32,
    pub last_blocker_count: u32,
    pub last_plate_count: u32,
    /// Solver's total minimum push count for the current puzzle. 0 = unknown.
    pub last_min_pushes: u32,
    /// Worst (smallest) per-stone push count in the optimal solution.
    /// Always >= ABSOLUTE_FLOOR_PER_STONE for any returned puzzle.
    pub last_per_stone_min: u32,
    /// Set when generation couldn't produce a puzzle meeting the 20-per-stone
    /// floor in the allotted attempts. The HUD shows an error and the current
    /// puzzle (if any) stays in place.
    pub generation_failed: bool,
    pub victory_pos: (i32, i32),
}

/// Tracks an in-progress charged push.
#[derive(Resource, Default)]
pub struct PushState {
    pub target: Option<Entity>,
    pub dir: IVec2,
    pub charge: f32,
}

impl PushState {
    pub fn clear(&mut self) {
        self.target = None;
        self.dir = IVec2::ZERO;
        self.charge = 0.0;
    }
}

/// Trigger a brand-new puzzle generation. Fired by the R key and the "Next"
/// UI button. Name is kept for the existing R-key handler — semantically
/// this is "next puzzle," not "reset current puzzle."
#[derive(Event)]
pub struct ResetPuzzleEvent;

/// Reset stones/blockers/player to the current puzzle's initial positions
/// without regenerating. Fired by the "Reset" UI button. Fast because no
/// solver runs.
#[derive(Event)]
pub struct RetryPuzzleEvent;

/// Two-phase puzzle generation. When the user requests a new puzzle, the old
/// one is despawned and `seed` is set with `frames_waited = 0`. The next
/// frame, the actual (potentially long) generation runs. The intermediate
/// frame lets the "Generating…" loading text render before we block — without
/// it the browser tab would freeze on the previous puzzle until the new one
/// finished generating.
#[derive(Resource, Default)]
pub struct PendingGeneration {
    pub seed: Option<u64>,
    pub frames_waited: u32,
}

/// Maps grid cells to the bowl id that contains them. Cells absent from the
/// map are "outside" — the open floor region. A block's allowed-movement
/// region is whichever entry (or absence) corresponds to its current cell.
#[derive(Resource, Default)]
pub struct BowlMap {
    pub cells: HashMap<(i32, i32), u32>,
}

/// Stores the most recently generated layout so the "Reset" button can
/// restart it without rerunning the (slow) solver-validated generator.
#[derive(Resource, Default)]
pub struct CurrentPuzzle {
    pub layout: Option<crate::generator::GeneratedLayout>,
}

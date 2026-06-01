//! Gate templates and the ASCII map DSL used to author them.
//!
//! A map is a list of equal-length rows; the FIRST row is the highest `y`
//! (top of the room). Cell at row `r`, col `c` maps to
//! `(origin.0 + c, origin.1 - r)`. Characters:
//!
//! ```text
//!   '#' wall                 '.' floor
//!   'M' main block (floor)   'G' main goal tile (floor)
//!   'B' instrumental block   '@' player start (floor)
//! ```
//!
//! Any interior cell the map does NOT declare as floor becomes a wall (see
//! `walls_filling_interior`), so the playable area is exactly the authored
//! shape — that's what lets a small gate sit inside the larger room without
//! the player wandering into undefined space.

use crate::config::{GRID_X_MAX, GRID_X_MIN, GRID_Y_MAX, GRID_Y_MIN};

#[derive(Default)]
pub struct ParsedMap {
    /// Every walkable cell the map declares.
    pub floors: Vec<(i32, i32)>,
    pub main_block: Option<(i32, i32)>,
    pub main_goal: Option<(i32, i32)>,
    /// Pushable obstacle blocks (blockers) that gate the main block's path.
    pub instrumental: Vec<(i32, i32)>,
    /// Goal stones for multi-goal motifs — each must land on a plate.
    pub goal_stones: Vec<(i32, i32)>,
    /// Plates for multi-goal motifs (a goal stone resting on each = win).
    pub plates: Vec<(i32, i32)>,
    pub player: Option<(i32, i32)>,
}

/// Parse an ASCII map. `origin` is the (x, y) of the TOP-LEFT cell.
pub fn parse_map(rows: &[&str], origin: (i32, i32)) -> ParsedMap {
    let mut m = ParsedMap::default();
    for (r, row) in rows.iter().enumerate() {
        for (c, ch) in row.chars().enumerate() {
            let cell = (origin.0 + c as i32, origin.1 - r as i32);
            match ch {
                '#' => {} // wall — simply not a floor cell
                'M' => {
                    m.floors.push(cell);
                    m.main_block = Some(cell);
                }
                'G' => {
                    m.floors.push(cell);
                    m.main_goal = Some(cell);
                }
                'B' => {
                    m.floors.push(cell);
                    m.instrumental.push(cell);
                }
                'S' => {
                    m.floors.push(cell);
                    m.goal_stones.push(cell);
                }
                'P' => {
                    m.floors.push(cell);
                    m.plates.push(cell);
                }
                '@' => {
                    m.floors.push(cell);
                    m.player = Some(cell);
                }
                _ => m.floors.push(cell), // '.' and anything else: floor
            }
        }
    }
    m
}

/// Every interior cell NOT in `floors` — the walls that confine the player to
/// the authored area.
pub fn walls_filling_interior(floors: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut walls = Vec::new();
    for gx in GRID_X_MIN..=GRID_X_MAX {
        for gy in GRID_Y_MIN..=GRID_Y_MAX {
            let c = (gx, gy);
            if !floors.contains(&c) {
                walls.push(c);
            }
        }
    }
    walls
}

/// Stage 1a: one hand-authored gate. The main block `M` must reach goal `G`,
/// but instrumental block `B` blocks the 1-wide channel they share. The
/// player starts in a service row (bottom) connected to the channel only by
/// cornered 1-wide stubs — passable to the player, impossible for a block to
/// be pushed through. So the player must (1) push `B` up into the pocket to
/// clear the channel, then (2) circle back via the service row to get behind
/// `M` and push it across. Two forced, ordered steps.
///
/// ```text
///   #############
///   ######.######   <- pocket (B's destination)
///   .....MB....G.   <- channel: M, gate block B, goal G
///   .#####.######   <- connectors at the far-left and the gate column
///   ...@...######   <- player service row
///   #############
/// ```
/// The minimal depth-1 reference gate: shove one blocker aside, then push the
/// main block across.
pub const GATE_1A: &[&str] = &[
    "#############",
    "######.######",
    ".....MB....G.",
    ".#####.######",
    "...@...######",
    "#############",
];

/// Top-left origin of `GATE_1A` within the interior grid.
pub const GATE_1A_ORIGIN: (i32, i32) = (-6, 2);

/// Stage 1b (validation): a genuine two-step dependency *chain*.
///
/// The main block `M` sits against blocker `B1`, which plugs the channel to
/// goal `G`. `B1` can only be cleared by pushing it UP into the pocket, which
/// requires standing in the 1-wide branch directly below it. The foot of that
/// branch is a T-junction in the lower corridor, and blocker `B2` sits on the
/// junction — so the player must first shove `B2` aside (rightward, into the
/// dead-end stub) before the branch is reachable at all. `M` itself can't be
/// pushed past `B1` until `B1` is gone, and the player can only get *behind*
/// `M` via the far-left connector. Net forced order: **B2 → B1 → M**.
///
/// `M`/`B1` can't be cheesed by shoving `B1` sideways: `M` plugs `B1`'s left,
/// and `B1`'s pocket is sealed except downward, so `B1` only moves up.
///
/// ```text
///   ######.######   pocket (B1's destination)
///   #....MB....G#   channel: M, gate block B1, goal G
///   #.####.######   far-left connector + 1-wide branch to B1's push spot
///   #.####.######
///   #.@...B..####   service corridor: player @, junction block B2, dead-end stub
/// ```
pub const GATE_1B: &[&str] = &[
    "######.######",
    "#....MB....G#",
    "#.####.######",
    "#.####.######",
    "#.@...B..####",
];

/// Top-left origin of `GATE_1B` within the interior grid.
pub const GATE_1B_ORIGIN: (i32, i32) = (-6, 3);

/// **Push-access** motif — a different operation from the obstruction-removal
/// of 1A/1B. The main block `M`'s path to the goal is already clear; the catch
/// is that blocker `B` sits in the *only* cell the player can stand in to push
/// `M` toward the goal. So you must first walk around and shove `B` out of that
/// stand-cell, then get behind `M` and push it across. "Move one block so you
/// can move another."
///
/// Walls box `M` so it can only travel right, and its sole push stand-cell is
/// `B`'s; `B` is cleared by stepping above it and shoving it down into the open
/// cell below.
///
/// ```text
///   #######
///   #..####   (cell above B — where the player stands to shove it down)
///   #.BM.G#   B = blocker in the push-stand cell, M = main block, G = goal
///   #@.####   player; the cell below B is where B goes
///   #######
/// ```
pub const GATE_2A: &[&str] = &[
    "#######",
    "#..####",
    "#.BM.G#",
    "#@.####",
    "#######",
];

/// Top-left origin of `GATE_2A` within the interior grid.
pub const GATE_2A_ORIGIN: (i32, i32) = (-3, 2);

/// **Box-ordering** motif — multiple goal stones (`S`) and plates (`P`) where
/// the *delivery order* is forced by geometry. Two boxes feed a 1-wide
/// dead-end whose far cell is the back plate; once the near plate is filled the
/// back one is unreachable, so the back plate must be filled first. The boxes
/// start separated with an open service row above, so the player can get
/// behind each one (no two-boxes-in-a-row deadlock). The operation is "work out
/// the right order", not "clear an obstruction".
///
/// ```text
///   #########
///   #@......#   open service row — lets the player reach behind either box
///   #.S.S.PP#   two boxes (separated), then near + back plates (dead-end at right)
///   #########
/// ```
pub const GATE_3A: &[&str] = &[
    "#########",
    "#@......#",
    "#.S.S.PP#",
    "#########",
];

/// Top-left origin of `GATE_3A` within the interior grid.
pub const GATE_3A_ORIGIN: (i32, i32) = (-5, 2);

/// **Redirect** motif (the reliably-authorable cousin of park-and-retrieve):
/// the box can't be pushed straight onto its plate. You push it to a corner,
/// then reposition to a perpendicular side and push it from there onto the
/// plate — handling the same box in two phases with a walk-around between. The
/// operation is approach-planning, distinct from clearing an obstruction.
///
/// Box `S` can only land on plate `P` (below the corner) via a downward push,
/// and only reaches the corner via a rightward push, so the two pushes must be
/// from different sides with a reposition (up onto the ledge) in between.
///
/// ```text
///   ###..#   ledge the player climbs to get above the corner
///   @.S..#   player, box S, and the lane to the corner (far-right wall stops it)
///   ####P#   plate, directly below the corner cell
///   ######
/// ```
pub const GATE_4A: &[&str] = &[
    "###..#",
    "@.S..#",
    "####P#",
    "######",
];

/// Top-left origin of `GATE_4A` within the interior grid.
pub const GATE_4A_ORIGIN: (i32, i32) = (-2, 2);

/// The motif vocabulary: each entry is a distinct, solver-verified Sokoban
/// puzzle, and the composer picks one per seed. Variety here comes from
/// spanning *different operations* (obstruction removal, push-access,
/// box-ordering, redirect, …), not from re-skinning a single trick.
pub const GATES: &[(&[&str], (i32, i32))] = &[
    (GATE_1A, GATE_1A_ORIGIN), // obstruction removal — single shove
    (GATE_1B, GATE_1B_ORIGIN), // obstruction removal — two-step chain
    (GATE_2A, GATE_2A_ORIGIN), // push-access — move A to push B
    (GATE_3A, GATE_3A_ORIGIN), // box-ordering — fill the back plate first
    (GATE_4A, GATE_4A_ORIGIN), // redirect — push to corner, reposition, push onto plate
];

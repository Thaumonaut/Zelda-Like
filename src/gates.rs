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

/// One hand-authored gate: an ASCII template plus where its top-left cell
/// lands in the interior grid, and a short name for the HUD. The composer
/// stamps one of these per puzzle; every gate in `GATES` is solver-verified
/// solvable (see the `tests` module and `tools/`-style harness notes).
pub struct Gate {
    pub name: &'static str,
    pub rows: &'static [&'static str],
    pub origin: (i32, i32),
}

/// The hand-crafted gate library. Each entry is a self-contained reverse-
/// Sokoban "part": a main block `M` the player must deliver to goal `G`, with
/// instrumental blocks `B` that must be pre-cleared out of its path. They span
/// a small difficulty range (push count in the comments) so the composer can
/// vary intensity. New parts are authored here, verified solvable, then added.
pub const GATES: &[Gate] = &[
    Gate { name: "Service Detour", rows: GATE_DETOUR, origin: (-6, 2) }, // ~7 pushes
    Gate { name: "Crossing", rows: GATE_VERT, origin: (-3, 4) },        // ~5 pushes
    Gate { name: "Twin Detour", rows: GATE_TWIN, origin: (-6, 2) },     // ~12 pushes
    Gate { name: "Triple Detour", rows: GATE_TRIO, origin: (-6, 2) },   // ~13 pushes
];

/// **Service Detour** (single blocker, horizontal). `M` and `B` share a 1-wide
/// channel; the player starts in a service row reachable from the channel only
/// by cornered 1-wide stubs — passable on foot, impossible to push a block
/// through. So the player must (1) push `B` up into the pocket to clear the
/// channel, then (2) circle back via the service row to get behind `M` and
/// push it across. Two forced, ordered steps.
///
/// ```text
///   #############
///   ######.######   <- pocket (B's destination)
///   .....MB....G.   <- channel: M, gate block B, goal G
///   .#####.######   <- connectors at the far-left and the gate column
///   ...@...######   <- player service row
///   #############
/// ```
pub const GATE_DETOUR: &[&str] = &[
    "#############",
    "######.######",
    ".....MB....G.",
    ".#####.######",
    "...@...######",
    "#############",
];

/// **Crossing** (single blocker, vertical). The same idiom rotated 90°: `M`
/// climbs a 1-wide vertical channel to `G`, but `B` sits in the way. A 1-wide
/// channel block can only leave perpendicular to the channel, so `B`'s row is
/// widened — the player stands on the far side and shoves `B` sideways into a
/// pocket, then reaches below `M` via the two service columns and pushes it up.
///
/// ```text
///   #######
///   ###G###   <- goal at the top of the channel
///   #.#.#.#   <- service columns flank the channel
///   #..B..#   <- B's row is open both sides so it can be shoved aside
///   #.#.#.#
///   #.#M#.#   <- main block in the channel
///   #.#.#.#
///   #..@..#   <- bottom connector + player start
///   #######
/// ```
pub const GATE_VERT: &[&str] = &[
    "#######",
    "###G###",
    "#.#.#.#",
    "#..B..#",
    "#.#.#.#",
    "#.#M#.#",
    "#.#.#.#",
    "#..@..#",
    "#######",
];

/// **Twin Detour** (two blockers, horizontal). Two gate blocks, each with its
/// own pocket and service-row connector; both must be cleared before `M` can
/// run the length of the channel. Medium intensity (~12 pushes).
///
/// ```text
///   #############
///   ###.###.#####   <- two pockets
///   .M.B...B...G.   <- channel: M, two gate blocks, goal
///   .##.###.#####   <- left access + two connectors
///   @........####   <- player service row
///   #############
/// ```
pub const GATE_TWIN: &[&str] = &[
    "#############",
    "###.###.#####",
    ".M.B...B...G.",
    ".##.###.#####",
    "@........####",
    "#############",
];

/// **Triple Detour** (three blockers, horizontal). The hard tier — three
/// forced pre-clears down a long channel (~13 pushes).
///
/// ```text
///   #############
///   ###.##.##.###   <- three pockets
///   .M.B..B..B.G.   <- channel: M, three gate blocks, goal
///   .##.##.##.###   <- left access + three connectors
///   @.........###   <- player service row
///   #############
/// ```
pub const GATE_TRIO: &[&str] = &[
    "#############",
    "###.##.##.###",
    ".M.B..B..B.G.",
    ".##.##.##.###",
    "@.........###",
    "#############",
];

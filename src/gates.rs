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
use crate::rng::Pcg32;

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

/// Parse an ASCII map. `origin` is the (x, y) of the TOP-LEFT cell. Generic
/// over the row type so both the `&'static str` featured gates and the owned
/// `String` rows the part assembler builds can share one parser.
pub fn parse_map<S: AsRef<str>>(rows: &[S], origin: (i32, i32)) -> ParsedMap {
    let mut m = ParsedMap::default();
    for (r, row) in rows.iter().enumerate() {
        for (c, ch) in row.as_ref().chars().enumerate() {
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

// ----------------------------------------------------------------------------
// Part assembly — the procedural side of the library.
//
// The featured gates above are whole, hand-tuned rooms. Parts are *snap-together
// pieces* the generator concatenates left-to-right to build a fresh room each
// run. Every part is a fixed 4-row strip sharing one interface so any sequence
// composes into a valid channel:
//
//   row 0  POCKET    — wall, with a hole directly above each blocker
//   row 1  SPINE     — the channel the main block rides; blockers `B` sit here
//   row 2  CONNECTOR — wall, with a 1-wide stub directly below each blocker
//   row 3  SERVICE   — the player highway, open the full width
//
// The SPINE and SERVICE rows stay continuous across joins, so the main block
// runs the whole length on the spine while the player travels the service
// highway to reach below any blocker (push it up into its pocket) or back
// behind the main block. ENTRY supplies the block `M` plus a left-access shaft;
// EXIT supplies the goal `G`. Because a 1-wide channel block can only leave
// perpendicular, and every pocket is occupied by its own blocker once cleared,
// the main block is confined to horizontal travel — which keeps the assembled
// puzzle's state space small enough for the solver to verify every roll.
// ----------------------------------------------------------------------------

/// One snap-together piece. `w` is its column width; the four `&str` rows are
/// each exactly `w` wide.
pub struct Part {
    pub name: &'static str,
    pub w: i32,
    pub pocket: &'static str,
    pub spine: &'static str,
    pub conn: &'static str,
    pub service: &'static str,
}

/// Left cap: the main block `M` in the spine plus a 1-wide shaft (service →
/// connector → spine at col 0) so the player can climb up behind `M` to start
/// pushing it right. `@` seeds the player on the highway.
const ENTRY: Part = Part { name: "in", w: 3, pocket: "###", spine: ".M.", conn: ".##", service: "@.." };

/// Right cap: the goal `G` at the far end of the spine.
const EXIT: Part = Part { name: "out", w: 2, pocket: "##", spine: ".G", conn: "##", service: ".." };

/// Index into `MIDDLES` for the width-1 filler (used to pad to an exact width).
const FILLER_IDX: usize = 0;
/// Indices of the gate-bearing parts, one of which is always placed so every
/// assembly has at least one forced pre-clear.
const GATE1_IDX: usize = 2;
const GATE2_IDX: usize = 3;

/// The interior part library. `S` is spacing/rhythm; `Gn` carry blockers.
pub const MIDDLES: &[Part] = &[
    Part { name: "S",   w: 1, pocket: "#",     spine: ".",     conn: "#",     service: "."     },
    Part { name: "gap", w: 2, pocket: "##",    spine: "..",    conn: "##",    service: ".."    },
    Part { name: "g1",  w: 3, pocket: "#.#",   spine: ".B.",   conn: "#.#",   service: "..."   },
    Part { name: "g2",  w: 5, pocket: "#.#.#", spine: ".B.B.", conn: "#.#.#", service: "....." },
];

/// A procedurally assembled room: the 4 map rows, the top-left grid origin to
/// stamp them at, and a short human label (e.g. `"in+g1+gap+out"`) for the HUD.
pub struct AssembledRoom {
    pub rows: Vec<String>,
    pub origin: (i32, i32),
    pub label: String,
}

/// Y of the top (pocket) row. Places the 4-row band so the spine sits near the
/// vertical centre: pocket y=1, spine y=0, connector y=-1, service y=-2. The
/// pocket's ceiling (y=2) is undeclared, so it becomes wall and a blocker
/// shoved up into a pocket stops there.
const BAND_TOP_Y: i32 = 1;

/// Assemble a room from parts for `seed`. Picks a width budget, guarantees one
/// gate part, greedily fills and pads to the exact width, shuffles the order,
/// then concatenates ENTRY · middles · EXIT row-by-row. The result is always
/// in-bounds and well-formed; *solvability* is confirmed separately by the
/// generator running the solver over it.
pub fn assemble(seed: u64) -> AssembledRoom {
    let mut rng = Pcg32::new(seed);

    // Interior width 6..=10 → total 11..=15 (entry 3 + middles + exit 2).
    let budget = 6 + rng.gen_range(0, 5) as i32;

    let mut chosen: Vec<usize> = Vec::new();
    let mut remaining = budget;

    // One guaranteed gate so there's always at least one forced pre-clear.
    let first = if remaining >= MIDDLES[GATE2_IDX].w && rng.gen_range(0, 2) == 0 {
        GATE2_IDX
    } else {
        GATE1_IDX
    };
    chosen.push(first);
    remaining -= MIDDLES[first].w;

    // Greedily fill the rest with whatever fits.
    let mut guard = 0;
    while remaining > 0 && guard < 64 {
        guard += 1;
        let idx = rng.gen_range(0, MIDDLES.len() as u32) as usize;
        if MIDDLES[idx].w <= remaining {
            chosen.push(idx);
            remaining -= MIDDLES[idx].w;
        }
    }
    // Pad to the exact width with filler.
    while remaining > 0 {
        chosen.push(FILLER_IDX);
        remaining -= 1;
    }
    // Fisher–Yates so the guaranteed gate isn't always leftmost.
    for i in (1..chosen.len()).rev() {
        let j = rng.gen_range(0, (i + 1) as u32) as usize;
        chosen.swap(i, j);
    }

    let mut pocket = String::from(ENTRY.pocket);
    let mut spine = String::from(ENTRY.spine);
    let mut conn = String::from(ENTRY.conn);
    let mut service = String::from(ENTRY.service);
    let mut label = String::from(ENTRY.name);
    for &i in &chosen {
        let p = &MIDDLES[i];
        pocket.push_str(p.pocket);
        spine.push_str(p.spine);
        conn.push_str(p.conn);
        service.push_str(p.service);
        label.push('+');
        label.push_str(p.name);
    }
    pocket.push_str(EXIT.pocket);
    spine.push_str(EXIT.spine);
    conn.push_str(EXIT.conn);
    service.push_str(EXIT.service);
    label.push('+');
    label.push_str(EXIT.name);

    let width = pocket.chars().count() as i32;
    let origin = (-(width / 2), BAND_TOP_Y);
    AssembledRoom {
        rows: vec![pocket, spine, conn, service],
        origin,
        label,
    }
}

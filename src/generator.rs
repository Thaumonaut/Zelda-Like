//! Puzzle layout generation by gate composition.
//!
//! Rather than scrambling a random board and gating it with a solver, the
//! generator composes hand-authored, solver-verified *gate* templates. Each
//! gate is a small maneuvering pocket with a forced dependency (clear a
//! blocker, park a block) joined to its neighbours by block-proof passages, so
//! the player must resolve them in order to deliver the single `main_block` to
//! its `main_goal`. See the `gates` module for the templates.
//!
//! Stage 1a stamps a single gate with no randomness — enough to prove the
//! main-block win condition and the channel/service-route geometry. Multi-gate
//! chaining and the depth dial land in 1b.

use crate::solver::{solve, Puzzle};

#[derive(Clone)]
pub struct GeneratedLayout {
    pub goal_stones: Vec<(i32, i32)>,
    pub blocker_stones: Vec<(i32, i32)>,
    pub plates: Vec<(i32, i32)>,
    pub walls: Vec<(i32, i32)>,
    pub bowls: Vec<Vec<(i32, i32)>>,
    pub player: (i32, i32),
    /// The single block the player must deliver to `main_goal` to win.
    pub main_block: (i32, i32),
    /// Target tile for `main_block`; win fires when the block rests there.
    pub main_goal: (i32, i32),
    pub victory_pos: (i32, i32),
    pub seed: u64,
    /// Total push count of the composed solution (sum of gate depths). `None`
    /// until the gate-verification pass fills it in.
    pub solve_pushes: Option<usize>,
    /// Smallest per-gate forced push count; 0 until computed.
    pub per_stone_min_pushes: usize,
}

pub fn generate_layout(seed: u64) -> Option<GeneratedLayout> {
    compose_layout(seed)
}

/// Compose a room from gate templates. Stage 1a: a single gate, no randomness
/// yet — proves the main-block win condition and the channel/service-route
/// geometry end to end before multi-gate chaining lands in 1b.
pub fn compose_layout(seed: u64) -> Option<GeneratedLayout> {
    // Depth dial: pick a validated chain unit by its forced-dependency depth,
    // varied by the seed so successive puzzles differ. (v0 selects from the
    // authored library; stringing units into deeper chains is the next step.)
    let depth = (seed % crate::gates::MAX_GATE_DEPTH as u64) as u32 + 1;
    let (map, origin) = crate::gates::gate_for_depth(depth);
    let m = crate::gates::parse_map(map, origin);
    let walls = crate::gates::walls_filling_interior(&m.floors);
    let main_block = m.main_block?;
    let main_goal = m.main_goal?;
    let player = m.player.unwrap_or(main_block);

    let mut layout = GeneratedLayout {
        goal_stones: Vec::new(),
        blocker_stones: m.instrumental,
        plates: Vec::new(),
        walls,
        bowls: Vec::new(),
        player,
        main_block,
        main_goal,
        victory_pos: main_goal,
        seed,
        solve_pushes: None,
        per_stone_min_pushes: 0,
    };

    // Verify the composed gate with the A* solver and record the optimal push
    // count. The solver's model is "deliver the one goal stone onto the one
    // plate"; we map the main block to that goal stone, the main goal tile to
    // the plate, and the instrumental blockers to obstacles it may also shove.
    // A gate that somehow isn't solvable is rejected (None) rather than shipped
    // — so the runtime's "generation failed" path catches a broken template.
    let puzzle = Puzzle {
        walls: layout.walls.clone(),
        plates: vec![layout.main_goal],
        player_start: layout.player,
        initial_goals: vec![layout.main_block],
        initial_blockers: layout.blocker_stones.clone(),
    };
    let result = solve(&puzzle)?;
    layout.solve_pushes = Some(result.pushes);
    layout.per_stone_min_pushes = result.per_stone_pushes.iter().min().copied().unwrap_or(0);

    Some(layout)
}

/// Derive a fresh puzzle seed from the reset counter and a time sample, mixed
/// with splitmix64-style avalanche so successive resets diverge widely.
pub fn next_seed(reset_count: u32, time_nanos: u64) -> u64 {
    let mut s = time_nanos
        ^ (reset_count as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ 0xDEAD_BEEF_CAFE_BABE_u64;
    s ^= s >> 30;
    s = s.wrapping_mul(0xBF58476D1CE4E5B9);
    s ^= s >> 27;
    s = s.wrapping_mul(0x94D049BB133111EB);
    s ^= s >> 31;
    if s == 0 {
        0xA5A5_A5A5_A5A5_A5A5_u64
    } else {
        s
    }
}

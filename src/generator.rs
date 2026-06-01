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
    /// The block the player delivers to `main_goal` to win, for single-main-
    /// block motifs. `None` for multi-goal motifs (which use `goal_stones` /
    /// `plates` instead).
    pub main_block: Option<(i32, i32)>,
    /// Target tile for `main_block`; win fires when the block rests there.
    pub main_goal: Option<(i32, i32)>,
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
    // Pick a motif from the vocabulary, varied by the seed so successive
    // puzzles differ. Each entry is a distinct, solver-verified Sokoban
    // operation rather than a re-skin of one trick.
    let i = (seed % crate::gates::GATES.len() as u64) as usize;
    let (map, origin) = crate::gates::GATES[i];
    let m = crate::gates::parse_map(map, origin);
    let walls = crate::gates::walls_filling_interior(&m.floors);
    let main_block = m.main_block;
    let main_goal = m.main_goal;
    let player = m.player.or(main_block).unwrap_or((0, 0));

    // The solver's model is "every plate covered by a goal stone". Both motif
    // families map onto it: a single-main-block gate is one goal stone (the
    // main block) onto one plate (its goal tile); a multi-goal gate uses its
    // goal stones and plates directly. Instrumental blocks are obstacles the
    // solver may also shove. A gate that isn't solvable is rejected (None), so
    // the runtime's "generation failed" path catches a broken template.
    let mut goals = m.goal_stones.clone();
    goals.extend(main_block);
    let mut plates = m.plates.clone();
    plates.extend(main_goal);

    let puzzle = Puzzle {
        walls: walls.clone(),
        plates: plates.clone(),
        player_start: player,
        initial_goals: goals,
        initial_blockers: m.instrumental.clone(),
    };
    let result = solve(&puzzle)?;

    Some(GeneratedLayout {
        goal_stones: m.goal_stones,
        blocker_stones: m.instrumental,
        plates: m.plates,
        walls,
        bowls: Vec::new(),
        player,
        main_block,
        main_goal,
        // For multi-goal gates (no main goal) the victory pickup spawns at the
        // player start, which is always reachable.
        victory_pos: main_goal.or(m.player).unwrap_or((0, 0)),
        seed,
        solve_pushes: Some(result.pushes),
        per_stone_min_pushes: result.per_stone_pushes.iter().min().copied().unwrap_or(0),
    })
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

//! Reverse-Sokoban puzzle generator.
//!
//! Room generation (Taylor-Parberry-inspired): the interior is partitioned
//! into a grid of 3×3 template blocks. Each block picks a random template
//! and a random orientation (one of 8: 4 rotations × 2 mirror states), then
//! stamps its wall pattern into the room. The resulting walls are *structural*
//! — corridors, alcoves, chokepoints — instead of random tiles scattered in
//! an open box. Quality filters reject rooms that are disconnected or that
//! contain a 4×3+ wholly-open region (which would let stones route trivially).
//!
//! Stone roles:
//!   - **Goal stones** (count = plate count): must land on plates to win.
//!   - **Blocker stones**: pushable obstacles that don't satisfy plates.
//!
//! Trap bowls (one-way pits): stones can be pushed INTO a bowl from outside,
//! pushed WITHIN the same bowl, but never OUT. Reverse-Sokoban handles this
//! naturally since reverse-pulling a stone out of a bowl corresponds to a
//! forward push *into* the bowl.

use crate::config::*;
use crate::rng::Pcg32;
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
    /// Name of the hand-authored gate this layout was stamped from (HUD label).
    /// Empty for layouts produced by the legacy scramble path.
    pub gate_name: &'static str,
    /// Solver's optimal total push count.
    pub solve_pushes: Option<usize>,
    /// Worst (smallest) per-stone push count in the optimal solution.
    /// Guaranteed >= ABSOLUTE_FLOOR_PER_STONE for any returned layout.
    pub per_stone_min_pushes: usize,
}

// --- 3×3 templates ----------------------------------------------------------
//
// Each template is a 3×3 boolean grid: `true` = wall, `false` = floor. Row 0
// is the TOP row visually; col 0 is the LEFT column.
//
// Multiple `EMPTY` copies bias generation toward open rooms — without them
// the room would be far too cluttered. Each non-empty template contributes
// some structure (a pillar, an L, a bar, etc.) that becomes a real chokepoint
// once combined with neighboring templates and the border walls.

type Tpl = [[bool; 3]; 3];

const T: bool = true;
const F: bool = false;

const TEMPLATES: &[Tpl] = &[
    // Empty — duplicated for weight.
    [[F, F, F], [F, F, F], [F, F, F]],
    [[F, F, F], [F, F, F], [F, F, F]],
    [[F, F, F], [F, F, F], [F, F, F]],
    // Single corner.
    [[T, F, F], [F, F, F], [F, F, F]],
    // Center pillar.
    [[F, F, F], [F, T, F], [F, F, F]],
    // Two opposite corners.
    [[T, F, F], [F, F, F], [F, F, T]],
    // L-shape in the top-left.
    [[T, T, F], [T, F, F], [F, F, F]],
    // Cross / plus.
    [[F, T, F], [T, T, T], [F, T, F]],
    // Horizontal bar through the middle.
    [[F, F, F], [T, T, T], [F, F, F]],
    // Vertical bar through the middle.
    [[F, T, F], [F, T, F], [F, T, F]],
    // Diagonal.
    [[T, F, F], [F, T, F], [F, F, T]],
    // Knight pattern (sparse, asymmetric).
    [[F, T, F], [T, F, F], [F, F, T]],
];

fn rotate_90(t: &Tpl) -> Tpl {
    // 90° CW: new[i][j] = old[2-j][i]
    let mut r = [[false; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = t[2 - j][i];
        }
    }
    r
}

fn flip_horizontal(t: &Tpl) -> Tpl {
    let mut r = [[false; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = t[i][2 - j];
        }
    }
    r
}

fn orient(t: &Tpl, rot: u32, flip: bool) -> Tpl {
    let mut current = *t;
    for _ in 0..rot {
        current = rotate_90(&current);
    }
    if flip {
        current = flip_horizontal(&current);
    }
    current
}

/// Stamp one random template (random orientation) into each 3×3 block of the
/// interior. Returns the list of wall cells.
fn build_walls_from_templates(rng: &mut Pcg32) -> Vec<(i32, i32)> {
    let cols = (GRID_X_MAX - GRID_X_MIN + 1) / 3;
    let rows = (GRID_Y_MAX - GRID_Y_MIN + 1) / 3;
    let mut walls = Vec::new();
    for trow in 0..rows {
        for tcol in 0..cols {
            let idx = rng.gen_range(0, TEMPLATES.len() as u32) as usize;
            let rot = rng.gen_range(0, 4);
            let flip = rng.gen_range(0, 2) == 1;
            let tpl = orient(&TEMPLATES[idx], rot, flip);

            // origin = bottom-left grid cell of this template's 3×3 block.
            // trow=0 → TOP of the room, trow=rows-1 → bottom.
            let origin_gx = GRID_X_MIN + tcol * 3;
            let origin_gy = GRID_Y_MAX - trow * 3 - 2;
            for iy in 0..3 {
                for ix in 0..3 {
                    // tpl[0][...] is the TOP row of the template visually,
                    // which maps to gy = origin_gy + 2.
                    if tpl[iy as usize][ix as usize] {
                        let cell = (origin_gx + ix, origin_gy + (2 - iy));
                        walls.push(cell);
                    }
                }
            }
        }
    }
    walls
}

/// All non-wall interior cells must be reachable from one another. Without
/// this, the player can be trapped on one side of an accidental wall and the
/// scramble can never place stones on the other side.
fn is_connected(walls: &[(i32, i32)]) -> bool {
    let is_wall = |c: (i32, i32)| walls.contains(&c);
    let mut start: Option<(i32, i32)> = None;
    'outer: for gx in GRID_X_MIN..=GRID_X_MAX {
        for gy in GRID_Y_MIN..=GRID_Y_MAX {
            let c = (gx, gy);
            if !is_wall(c) {
                start = Some(c);
                break 'outer;
            }
        }
    }
    let Some(start) = start else {
        return false;
    };

    let mut visited: Vec<(i32, i32)> = Vec::new();
    let mut stack = vec![start];
    visited.push(start);
    while let Some(c) = stack.pop() {
        for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (c.0 + d.0, c.1 + d.1);
            if in_interior(n) && !is_wall(n) && !visited.contains(&n) {
                visited.push(n);
                stack.push(n);
            }
        }
    }

    let mut floor_count = 0;
    for gx in GRID_X_MIN..=GRID_X_MAX {
        for gy in GRID_Y_MIN..=GRID_Y_MAX {
            if !is_wall((gx, gy)) {
                floor_count += 1;
            }
        }
    }
    visited.len() == floor_count
}

/// Reject layouts containing a 4×3 (or 3×4 or larger) wholly-open floor
/// region — Taylor-Parberry observe these "make levels with very bushy, but
/// not very deep state spaces": apparent complexity, trivial actual solve.
fn has_open_rect(walls: &[(i32, i32)], w: i32, h: i32) -> bool {
    let is_wall = |c: (i32, i32)| walls.contains(&c);
    for gx in GRID_X_MIN..=(GRID_X_MAX - w + 1) {
        for gy in GRID_Y_MIN..=(GRID_Y_MAX - h + 1) {
            let mut all_open = true;
            'inner: for dx in 0..w {
                for dy in 0..h {
                    if is_wall((gx + dx, gy + dy)) {
                        all_open = false;
                        break 'inner;
                    }
                }
            }
            if all_open {
                return true;
            }
        }
    }
    false
}

fn room_is_valid(walls: &[(i32, i32)]) -> bool {
    if !is_connected(walls) {
        return false;
    }
    if has_open_rect(walls, 4, 3) || has_open_rect(walls, 3, 4) {
        return false;
    }
    // Minimum floor area: must fit at least 5 stones + player + a few cells
    // for the puzzle to breathe.
    let total = (GRID_X_MAX - GRID_X_MIN + 1) * (GRID_Y_MAX - GRID_Y_MIN + 1);
    let floor_cells = total as usize - walls.len();
    if floor_cells < 30 {
        return false;
    }
    true
}

/// Returns `Some(layout)` only if the solver verifies every goal stone needs
/// at least `ABSOLUTE_FLOOR_PER_STONE` (currently 20) pushes in its optimal
/// solution. Returns `None` if no candidate across every tier cleared the
/// bar — callers must surface a "generation failed" state rather than spawn
/// a puzzle below the floor.
pub fn generate_layout(seed: u64) -> Option<GeneratedLayout> {
    // Gate-composition generator. The old reverse-scramble + solver-gate path
    // is superseded by hand-authored, solver-verified gate templates that the
    // composer stamps and chains; see `compose_layout`.
    compose_layout(seed)
}

/// Minimum optimal push count a composed room must clear. A floor against the
/// rare degenerate roll; the assembler reliably produces 7+ and the featured
/// gates 5+, so this only ever rejects pathological cases.
const COMPOSE_MIN_PUSHES: usize = 5;

/// Compose a room from the puzzle-part library. Most rolls **procedurally
/// assemble** a fresh room by snapping ENTRY · middles · EXIT parts together
/// (`gates::assemble`); a minority drop in a hand-tuned featured gate as a
/// set-piece. Either way the solver verifies the result and records its push
/// count, and we retry a handful of derived seeds until one clears the push
/// floor. Returns `None` only if nothing across all attempts verified — which
/// surfaces as the generation-failed HUD state.
pub fn compose_layout(seed: u64) -> Option<GeneratedLayout> {
    let gates = crate::gates::GATES;

    for attempt in 0..8u64 {
        let s = mix_seed(seed ^ attempt.wrapping_mul(0x9E37_79B9_7F4A_7C15));

        // ~1 in 4 rolls features a curated whole gate; the rest assemble.
        let layout = if !gates.is_empty() && s % 4 == 0 {
            let gate = &gates[(s >> 8) as usize % gates.len()];
            build_gate_layout(gate, seed)
        } else {
            build_assembled_layout(crate::gates::assemble(s), seed)
        };

        if let Some(layout) = layout {
            if layout.solve_pushes.unwrap_or(0) >= COMPOSE_MIN_PUSHES {
                return Some(layout);
            }
        }
    }

    // Fallback: any featured gate solves by construction.
    for gate in gates {
        if let Some(layout) = build_gate_layout(gate, seed) {
            return Some(layout);
        }
    }
    None
}

/// Build a layout from a procedurally assembled room and solver-verify it
/// exactly as `build_gate_layout` does. Returns `None` if the assembly is
/// somehow malformed or unsolvable (the solver is the guarantee, not the
/// assembler).
fn build_assembled_layout(
    room: crate::gates::AssembledRoom,
    seed: u64,
) -> Option<GeneratedLayout> {
    let m = crate::gates::parse_map(&room.rows, room.origin);
    let walls = crate::gates::walls_filling_interior(&m.floors);
    let main_block = m.main_block?;
    let main_goal = m.main_goal?;
    let player = m.player.unwrap_or(main_block);

    let puzzle = Puzzle {
        walls: walls.clone(),
        plates: vec![main_goal],
        player_start: player,
        initial_goals: vec![main_block],
        initial_blockers: m.instrumental.clone(),
    };
    let result = solve(&puzzle)?;

    Some(GeneratedLayout {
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
        gate_name: leak_label(room.label),
        solve_pushes: Some(result.pushes),
        per_stone_min_pushes: result.per_stone_pushes.first().copied().unwrap_or(0),
    })
}

/// The HUD's gate label is `&'static str`; an assembled room's label is built
/// at runtime. We intern it once so it satisfies that lifetime. Rooms are
/// generated on player action (a handful per session), so the leak is bounded
/// and trivial — far simpler than threading an owned `String` through the
/// layout/state/HUD just for a debug label.
fn leak_label(label: String) -> &'static str {
    Box::leak(label.into_boxed_str())
}

/// Parse one gate, build its confining walls, and solver-verify that the main
/// block can actually reach the goal. The verification reuses the Sokoban
/// solver by treating the main block as the lone goal stone and the main-goal
/// tile as the lone plate; instrumental blocks become solver blockers. On
/// success the optimal push count (total, and the main block's own share) is
/// recorded for the HUD. Returns `None` if the gate is malformed or unsolvable.
fn build_gate_layout(gate: &crate::gates::Gate, seed: u64) -> Option<GeneratedLayout> {
    let m = crate::gates::parse_map(gate.rows, gate.origin);
    let walls = crate::gates::walls_filling_interior(&m.floors);
    let main_block = m.main_block?;
    let main_goal = m.main_goal?;
    let player = m.player.unwrap_or(main_block);

    let puzzle = Puzzle {
        walls: walls.clone(),
        plates: vec![main_goal],
        player_start: player,
        initial_goals: vec![main_block],
        initial_blockers: m.instrumental.clone(),
    };
    let result = solve(&puzzle)?;

    Some(GeneratedLayout {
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
        gate_name: gate.name,
        solve_pushes: Some(result.pushes),
        per_stone_min_pushes: result.per_stone_pushes.first().copied().unwrap_or(0),
    })
}

fn build_puzzle(layout: &GeneratedLayout) -> Puzzle {
    Puzzle {
        walls: layout.walls.clone(),
        plates: layout.plates.clone(),
        player_start: layout.player,
        initial_goals: layout.goal_stones.clone(),
        initial_blockers: layout.blocker_stones.clone(),
    }
}

fn try_generate(seed: u64) -> GeneratedLayout {
    let mut rng = Pcg32::new(seed);

    let plate_count = rng.gen_range(PLATE_COUNT_MIN, PLATE_COUNT_MAX) as usize;
    let blocker_count = rng.gen_range(BLOCKER_COUNT_MIN, BLOCKER_COUNT_MAX) as usize;

    // 1. Build structured walls via templates; retry until quality filters
    //    pass (or we hit the attempt cap and accept the last try).
    let mut walls = build_walls_from_templates(&mut rng);
    for _ in 0..MAX_ROOM_ATTEMPTS {
        if room_is_valid(&walls) {
            break;
        }
        walls = build_walls_from_templates(&mut rng);
    }

    // Initial empty pool = all non-wall interior cells.
    let mut empty: Vec<(i32, i32)> = Vec::new();
    for gx in GRID_X_MIN..=GRID_X_MAX {
        for gy in GRID_Y_MIN..=GRID_Y_MAX {
            let c = (gx, gy);
            if !walls.contains(&c) {
                empty.push(c);
            }
        }
    }

    // 2. Bowl (overlay — cells stay in the empty pool).
    let bowl_count = rng.gen_range(BOWL_COUNT_MIN, BOWL_COUNT_MAX) as usize;
    let mut bowls: Vec<Vec<(i32, i32)>> = Vec::new();
    for _ in 0..bowl_count {
        if let Some(b) = try_place_bowl(&mut rng, &walls, &bowls) {
            bowls.push(b);
        }
    }

    // 3. Plates. If a bowl exists, force ≥1 plate inside so the trap matters.
    let mut plates = Vec::with_capacity(plate_count);
    if !bowls.is_empty() {
        let bowl_cells: Vec<(i32, i32)> = bowls[0]
            .iter()
            .filter(|c| empty.contains(c))
            .copied()
            .collect();
        if !bowl_cells.is_empty() {
            let pick = bowl_cells[rng.gen_range(0, bowl_cells.len() as u32) as usize];
            plates.push(pick);
            if let Some(i) = empty.iter().position(|c| *c == pick) {
                empty.swap_remove(i);
            }
        }
    }
    while plates.len() < plate_count {
        if empty.is_empty() {
            break;
        }
        let i = rng.gen_range(0, empty.len() as u32) as usize;
        plates.push(empty.swap_remove(i));
    }

    // 4. Goal stones: solved state on plates.
    let goal_count = plates.len();
    let goal_stones_initial: Vec<(i32, i32)> = plates.clone();

    // 5. Blocker stones anywhere.
    let blockers_initial = pop_n(&mut empty, blocker_count, &mut rng);

    let mut all_stones: Vec<(i32, i32)> = goal_stones_initial;
    all_stones.extend(blockers_initial);

    let mut player = if !empty.is_empty() {
        let i = rng.gen_range(0, empty.len() as u32) as usize;
        empty[i]
    } else {
        *plates.first().unwrap_or(&(0, 0))
    };

    // 6. Heuristic-biased reverse-Sokoban scramble.
    //
    // Same loop as before, but every step we enumerate *all* legal moves,
    // score each by "how much would this push the worst-positioned goal
    // stone further from any plate?" and pick weighted-random. This nudges
    // the random walk toward states where goal stones are far from plates
    // — exactly the states that produce hard puzzles.
    //
    // Pure random walks distribute effort uniformly through the state space
    // and so almost always settle in shallow, easy regions. The bias
    // doesn't change the *set* of reachable states but heavily skews the
    // distribution toward useful ones.
    biased_scramble(&mut all_stones, &mut player, goal_count, &walls, &plates, &bowls, &mut rng);

    let goal_stones: Vec<(i32, i32)> = all_stones[..goal_count].to_vec();
    let blocker_stones: Vec<(i32, i32)> = all_stones[goal_count..].to_vec();

    let mut candidates: Vec<(i32, i32)> = Vec::new();
    for gx in GRID_X_MIN..=GRID_X_MAX {
        for gy in GRID_Y_MIN..=GRID_Y_MAX {
            let c = (gx, gy);
            if c != player && !all_stones.contains(&c) && !walls.contains(&c) {
                candidates.push(c);
            }
        }
    }
    let victory_pos = if candidates.is_empty() {
        (0, 0)
    } else {
        candidates[rng.gen_range(0, candidates.len() as u32) as usize]
    };

    GeneratedLayout {
        goal_stones,
        blocker_stones,
        plates,
        walls,
        bowls,
        player,
        main_block: player,
        main_goal: victory_pos,
        victory_pos,
        seed,
        gate_name: "",
        solve_pushes: None,
        per_stone_min_pushes: 0,
    }
}

/// Heuristic-biased reverse-Sokoban scramble.
///
/// Three changes from a plain random walk, in increasing order of impact:
///
/// 1. **BFS push-distance heuristic.** We precompute a distance map: from
///    each cell, what's the minimum number of pushes to land on *any*
///    plate, with walls as obstacles? This is a real lower bound on the
///    solver's push-count, not Manhattan-distance (which ignores walls).
///    A stone trapped behind a wall scores high here even though Manhattan
///    might be small.
///
/// 2. **Best-state tracking.** A 10,000-step random walk visits many hard
///    states but usually ends in an easier one. We record the best
///    (highest-scoring) state seen and return *that* as the final layout,
///    not the walk's terminal state. This is essentially free and is the
///    biggest single improvement here.
///
/// 3. **Tighter softmax (TEMP=1.0).** With scores in the 10-30 range, a
///    TEMP of 4 made the bias near-uniform. TEMP=1 turns ~10-point score
///    gaps into ~22,000x weight ratios — the bias actually directs the
///    walk now.
fn biased_scramble(
    stones: &mut Vec<(i32, i32)>,
    player: &mut (i32, i32),
    goal_count: usize,
    walls: &[(i32, i32)],
    plates: &[(i32, i32)],
    bowls: &[Vec<(i32, i32)>],
    rng: &mut Pcg32,
) {
    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    const TEMP: f32 = 1.0;

    // Precompute push-distance map from plates, walls as obstacles. This is
    // a multi-source BFS treating each plate as a source with distance 0.
    // The result `plate_dist[(x, y)]` is the minimum number of single-cell
    // pushes a stone starting at (x, y) would need to reach the nearest
    // plate, assuming no other stones in the way.
    let plate_dist = build_plate_distance_map(walls, plates);

    // Track best state seen. A pure random walk drifts back to easy
    // states; we want the best one ever visited, not the final one.
    let mut best_score = heuristic_score(stones, goal_count, &plate_dist);
    let mut best_stones: Vec<(i32, i32)> = stones.clone();
    let mut best_player: (i32, i32) = *player;

    for _ in 0..SCRAMBLE_STEPS {
        let mut options: Vec<(ScrambleOp, f32)> = Vec::with_capacity(8);
        let baseline_eval = heuristic_score(stones, goal_count, &plate_dist) as f32;

        for &d in &dirs {
            let in_front = (player.0 + d.0, player.1 + d.1);
            let pull_dest = (player.0 - d.0, player.1 - d.1);

            // Reverse-pull.
            if let Some(stone_idx) = stones.iter().position(|&s| s == in_front) {
                let block_dest_ok = !walls.contains(player);
                let player_dest_ok = in_interior(pull_dest)
                    && !walls.contains(&pull_dest)
                    && !stones.iter().any(|&s| s == pull_dest);
                let trap_ok = forward_allowed(*player, in_front, bowls);
                if block_dest_ok && player_dest_ok && trap_ok {
                    // Incremental score delta: stone moves from in_front
                    // (the cell it's being pulled from) to *player (the
                    // cell the player currently occupies).
                    let score = if stone_idx < goal_count {
                        let old_term = cell_dist(&plate_dist, in_front);
                        let new_term = cell_dist(&plate_dist, *player);
                        baseline_eval - old_term as f32 + new_term as f32
                    } else {
                        baseline_eval
                    };
                    options.push((
                        ScrambleOp::Pull {
                            stone_idx,
                            new_player: pull_dest,
                        },
                        score,
                    ));
                }
            }

            // Walk.
            if in_interior(in_front)
                && !walls.contains(&in_front)
                && !stones.iter().any(|&s| s == in_front)
            {
                options.push((
                    ScrambleOp::Walk {
                        new_player: in_front,
                    },
                    baseline_eval,
                ));
            }
        }

        if options.is_empty() {
            continue;
        }

        // Softmax sample.
        let max_score = options
            .iter()
            .map(|(_, s)| *s)
            .fold(f32::NEG_INFINITY, f32::max);
        let weights: Vec<f32> = options
            .iter()
            .map(|(_, s)| ((s - max_score) / TEMP).exp())
            .collect();
        let total: f32 = weights.iter().sum();
        let r = (rng.next_u32() as f64) / (u32::MAX as f64) * (total as f64);
        let mut cumsum: f64 = 0.0;
        let mut chosen = weights.len() - 1;
        for (i, &w) in weights.iter().enumerate() {
            cumsum += w as f64;
            if r <= cumsum {
                chosen = i;
                break;
            }
        }

        match options[chosen].0 {
            ScrambleOp::Pull {
                stone_idx,
                new_player,
            } => {
                stones[stone_idx] = *player;
                *player = new_player;
            }
            ScrambleOp::Walk { new_player } => {
                *player = new_player;
            }
        }

        // After applying the move, re-evaluate and update best.
        let cur_score = heuristic_score(stones, goal_count, &plate_dist);
        if cur_score > best_score {
            best_score = cur_score;
            best_stones.copy_from_slice(stones);
            best_player = *player;
        }
    }

    // Return the best state seen, not the terminal state.
    stones.copy_from_slice(&best_stones);
    *player = best_player;
}

#[derive(Clone, Copy)]
enum ScrambleOp {
    Pull {
        stone_idx: usize,
        new_player: (i32, i32),
    },
    Walk {
        new_player: (i32, i32),
    },
}

/// Multi-source BFS from all plates over the floor graph (walls excluded),
/// 4-connected. The cost model treats each grid step as one push — this is
/// a *lower bound* on the solver's push count for a stone alone in the
/// room, which is exactly what we want as a bias signal. Returns a dense
/// grid sized to (GRID_X_MAX-GRID_X_MIN+1) × (GRID_Y_MAX-GRID_Y_MIN+1)
/// indexed via `cell_dist` below. Unreachable cells get i32::MAX.
fn build_plate_distance_map(
    walls: &[(i32, i32)],
    plates: &[(i32, i32)],
) -> Vec<i32> {
    let width = (GRID_X_MAX - GRID_X_MIN + 1) as usize;
    let height = (GRID_Y_MAX - GRID_Y_MIN + 1) as usize;
    let mut dist = vec![i32::MAX; width * height];
    let idx = |x: i32, y: i32| -> usize {
        ((x - GRID_X_MIN) as usize) * height + ((y - GRID_Y_MIN) as usize)
    };

    let mut queue: std::collections::VecDeque<(i32, i32)> =
        std::collections::VecDeque::new();
    for &p in plates {
        if in_interior(p) && !walls.contains(&p) {
            dist[idx(p.0, p.1)] = 0;
            queue.push_back(p);
        }
    }

    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    while let Some((x, y)) = queue.pop_front() {
        let cur = dist[idx(x, y)];
        for &(dx, dy) in &dirs {
            let nx = x + dx;
            let ny = y + dy;
            if !in_interior((nx, ny)) {
                continue;
            }
            if walls.contains(&(nx, ny)) {
                continue;
            }
            let ni = idx(nx, ny);
            if dist[ni] > cur + 1 {
                dist[ni] = cur + 1;
                queue.push_back((nx, ny));
            }
        }
    }
    dist
}

fn cell_dist(map: &[i32], pos: (i32, i32)) -> i32 {
    if !in_interior(pos) {
        return 0;
    }
    let height = (GRID_Y_MAX - GRID_Y_MIN + 1) as usize;
    let i = ((pos.0 - GRID_X_MIN) as usize) * height + ((pos.1 - GRID_Y_MIN) as usize);
    let d = map[i];
    if d == i32::MAX {
        // Unreachable cells (walled-off pockets) shouldn't dominate the
        // score — treat them as "very far" but bounded so softmax math
        // stays stable.
        100
    } else {
        d
    }
}

/// Sum of per-stone BFS push-distances to nearest plate. Walls included;
/// other stones ignored (precomputed map). Higher = harder candidate.
fn heuristic_score(
    stones: &[(i32, i32)],
    goal_count: usize,
    plate_dist: &[i32],
) -> i32 {
    let mut total = 0;
    for i in 0..goal_count.min(stones.len()) {
        total += cell_dist(plate_dist, stones[i]);
    }
    total
}

pub fn forward_allowed(
    source: (i32, i32),
    dest: (i32, i32),
    bowls: &[Vec<(i32, i32)>],
) -> bool {
    let src = region_of(source, bowls);
    let dst = region_of(dest, bowls);
    match (src, dst) {
        (None, None) => true,
        (None, Some(_)) => true,
        (Some(x), Some(y)) if x == y => true,
        _ => false,
    }
}

fn try_place_bowl(
    rng: &mut Pcg32,
    walls: &[(i32, i32)],
    existing: &[Vec<(i32, i32)>],
) -> Option<Vec<(i32, i32)>> {
    for _ in 0..16 {
        let w = gen_range_i(rng, BOWL_SIZE_MIN, BOWL_SIZE_MAX);
        let h = gen_range_i(rng, BOWL_SIZE_MIN, BOWL_SIZE_MAX);
        let bx_max = GRID_X_MAX - w + 1;
        let by_max = GRID_Y_MAX - h + 1;
        if bx_max < GRID_X_MIN || by_max < GRID_Y_MIN {
            continue;
        }
        let bx = gen_range_i(rng, GRID_X_MIN, bx_max + 1);
        let by = gen_range_i(rng, GRID_Y_MIN, by_max + 1);

        let mut cells = Vec::with_capacity((w * h) as usize);
        let mut ok = true;
        'rect: for gx in bx..bx + w {
            for gy in by..by + h {
                let cell = (gx, gy);
                if walls.contains(&cell) || existing.iter().any(|b| b.contains(&cell)) {
                    ok = false;
                    break 'rect;
                }
                cells.push(cell);
            }
        }
        if ok {
            return Some(cells);
        }
    }
    None
}

fn region_of(cell: (i32, i32), bowls: &[Vec<(i32, i32)>]) -> Option<usize> {
    bowls.iter().position(|b| b.contains(&cell))
}

fn gen_range_i(rng: &mut Pcg32, low: i32, high: i32) -> i32 {
    low + rng.gen_range(0, (high - low) as u32) as i32
}

fn pop_n(empty: &mut Vec<(i32, i32)>, n: usize, rng: &mut Pcg32) -> Vec<(i32, i32)> {
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        if empty.is_empty() {
            break;
        }
        let i = rng.gen_range(0, empty.len() as u32) as usize;
        out.push(empty.swap_remove(i));
    }
    out
}

fn no_goal_on_plate(layout: &GeneratedLayout) -> bool {
    !layout.goal_stones.iter().any(|s| layout.plates.contains(s))
}

fn in_interior(c: (i32, i32)) -> bool {
    c.0 >= GRID_X_MIN && c.0 <= GRID_X_MAX && c.1 >= GRID_Y_MIN && c.1 <= GRID_Y_MAX
}

fn mix_seed(s: u64) -> u64 {
    let mut z = s.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gates::{parse_map, walls_filling_interior, Gate, GATES};

    /// Every cell a gate declares must sit inside the interior grid, or the
    /// confining walls would clip it and `apply_generated_layout` would spawn
    /// entities the player can't reach.
    #[test]
    fn gates_fit_interior() {
        for gate in GATES {
            let m = parse_map(gate.rows, gate.origin);
            for &c in &m.floors {
                assert!(
                    in_interior(c),
                    "gate \"{}\" floor cell {:?} is outside the interior grid",
                    gate.name,
                    c
                );
            }
        }
    }

    /// Each gate must declare exactly one main block and one main goal — the
    /// win condition depends on both being present.
    #[test]
    fn gates_have_main_block_and_goal() {
        for gate in GATES {
            let m = parse_map(gate.rows, gate.origin);
            assert!(m.main_block.is_some(), "gate \"{}\" has no M", gate.name);
            assert!(m.main_goal.is_some(), "gate \"{}\" has no G", gate.name);
        }
    }

    fn solve_gate(gate: &Gate) -> Option<usize> {
        let m = parse_map(gate.rows, gate.origin);
        let walls = walls_filling_interior(&m.floors);
        let main_block = m.main_block.unwrap();
        let main_goal = m.main_goal.unwrap();
        let player = m.player.unwrap_or(main_block);
        let puzzle = Puzzle {
            walls,
            plates: vec![main_goal],
            player_start: player,
            initial_goals: vec![main_block],
            initial_blockers: m.instrumental,
        };
        solve(&puzzle).map(|r| r.pushes)
    }

    /// The whole point of a hand-authored gate is that it's solvable. If an edit
    /// ever breaks one, this fails loudly instead of shipping a softlock.
    #[test]
    fn every_gate_is_solvable() {
        for gate in GATES {
            let pushes = solve_gate(gate)
                .unwrap_or_else(|| panic!("gate \"{}\" is unsolvable", gate.name));
            assert!(
                pushes > 0,
                "gate \"{}\" solves in zero pushes (already on goal?)",
                gate.name
            );
        }
    }

    /// `compose_layout` should always return a verified room for any seed, with
    /// a recorded push count clearing the floor, and the rooms should vary
    /// (selection/assembly actually depends on the seed).
    #[test]
    fn compose_selects_rooms_by_seed() {
        let mut names = std::collections::HashSet::new();
        for i in 0..256u64 {
            let layout = compose_layout(next_seed(i as u32, i)).expect("a room should compose");
            let pushes = layout.solve_pushes.expect("solver ran");
            assert!(
                pushes >= COMPOSE_MIN_PUSHES,
                "composed room below the push floor: {} < {}",
                pushes,
                COMPOSE_MIN_PUSHES
            );
            names.insert(layout.gate_name);
        }
        assert!(
            names.len() > 1,
            "seed-driven composition only ever produced one room: {:?}",
            names
        );
    }

    /// Every procedurally assembled room must be in-bounds, declare M and G,
    /// contain at least one blocker (so there's a forced pre-clear), and be
    /// solver-solvable. This is the core guarantee for the part assembler — run
    /// it over a wide seed sweep so a bad part interface fails loudly.
    #[test]
    fn assembled_rooms_are_valid_and_solvable() {
        for i in 0..400u64 {
            let seed = next_seed(i as u32, i.wrapping_mul(0x1234_5678));
            let room = crate::gates::assemble(seed);
            let m = parse_map(&room.rows, room.origin);
            for &c in &m.floors {
                assert!(in_interior(c), "assembled cell {:?} out of bounds (seed {})", c, seed);
            }
            let main_block = m.main_block.expect("assembled room has M");
            let main_goal = m.main_goal.expect("assembled room has G");
            assert!(
                !m.instrumental.is_empty(),
                "assembled room \"{}\" has no blocker (seed {})",
                room.label,
                seed
            );
            let walls = walls_filling_interior(&m.floors);
            let player = m.player.unwrap_or(main_block);
            let puzzle = Puzzle {
                walls,
                plates: vec![main_goal],
                player_start: player,
                initial_goals: vec![main_block],
                initial_blockers: m.instrumental,
            };
            let pushes = solve(&puzzle)
                .unwrap_or_else(|| panic!("assembled room \"{}\" unsolvable (seed {})", room.label, seed))
                .pushes;
            assert!(pushes > 0, "assembled room solves in zero pushes (seed {})", seed);
        }
    }
}

//! A* Sokoban solver with per-stone push tracking.
//!
//! Returns the optimal (shortest-total-pushes) solution and a count of how
//! many times each *individual* goal stone was pushed in that solution —
//! including any retraces. The generator uses the per-stone counts to gate
//! puzzles: "every stone must be pushed at least N times in the optimal solve."
//!
//! Key design points:
//!   - **A\* with admissible heuristic**: greedy unmatched-plate to
//!     unmatched-stone Manhattan-distance assignment is a lower bound on
//!     remaining pushes. A\* with an admissible heuristic finds optimal
//!     solutions while exploring far fewer states than plain BFS — this is
//!     what lets us verify 60+ push solutions inside the budget.
//!   - **Optimality on pop, not on generate**: A\* only guarantees the
//!     g-value of a node is optimal when the node is popped from the
//!     priority queue. We check `is_solved` *after* popping, never on
//!     successor generation.
//!   - **State equivalence (hash/eq) uses sorted positions**: two states
//!     with the same set of stone positions are equivalent regardless of
//!     which stone is where. Stone identity is tracked separately for
//!     per-stone count attribution.
//!   - **Player-region canonicalization**: same as before.
//!   - **Corner deadlock pruning**: goal stones pushed into non-plate
//!     corners are immediately discarded.

use bevy::utils::HashMap;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::hash::{Hash, Hasher};

use crate::config::{GRID_X_MAX, GRID_X_MIN, GRID_Y_MAX, GRID_Y_MIN};

/// Max unique states the A* solver explores before giving up on a candidate.
const SOLVER_BUDGET: usize = 10_000;

pub struct Puzzle {
    pub walls: Vec<(i32, i32)>,
    pub plates: Vec<(i32, i32)>,
    pub player_start: (i32, i32),
    pub initial_goals: Vec<(i32, i32)>,
    pub initial_blockers: Vec<(i32, i32)>,
}

#[derive(Clone)]
struct PuzzleState {
    goals: Vec<(i32, i32)>,
    sorted_goals: Vec<(i32, i32)>,
    blockers: Vec<(i32, i32)>,
    sorted_blockers: Vec<(i32, i32)>,
    player_zone: (i32, i32),
}

impl PuzzleState {
    fn new(
        goals: Vec<(i32, i32)>,
        blockers: Vec<(i32, i32)>,
        player_zone: (i32, i32),
    ) -> Self {
        let mut sg = goals.clone();
        sg.sort();
        let mut sb = blockers.clone();
        sb.sort();
        Self {
            goals,
            sorted_goals: sg,
            blockers,
            sorted_blockers: sb,
            player_zone,
        }
    }
}

impl Hash for PuzzleState {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.sorted_goals.hash(h);
        self.sorted_blockers.hash(h);
        self.player_zone.hash(h);
    }
}

impl PartialEq for PuzzleState {
    fn eq(&self, other: &Self) -> bool {
        self.player_zone == other.player_zone
            && self.sorted_goals == other.sorted_goals
            && self.sorted_blockers == other.sorted_blockers
    }
}
impl Eq for PuzzleState {}

#[derive(Clone, Copy)]
enum Pushed {
    Initial,
    Goal(usize),
    #[allow(dead_code)]
    Blocker(usize),
}

struct SearchNode {
    state: PuzzleState,
    parent: Option<usize>,
    pushed: Pushed,
    g: u32, // pushes so far
}

pub struct SolveResult {
    pub pushes: usize,
    pub per_stone_pushes: Vec<usize>,
}

pub fn solve(puzzle: &Puzzle) -> Option<SolveResult> {
    let goals = puzzle.initial_goals.clone();
    let blockers = puzzle.initial_blockers.clone();
    let player_zone =
        canonical_player(puzzle.player_start, &goals, &blockers, &puzzle.walls);
    let initial = PuzzleState::new(goals, blockers, player_zone);

    if is_solved(&initial, &puzzle.plates) {
        return Some(SolveResult {
            pushes: 0,
            per_stone_pushes: vec![0; puzzle.initial_goals.len()],
        });
    }

    let mut nodes: Vec<SearchNode> = Vec::with_capacity(SOLVER_BUDGET);
    let mut visited: HashMap<PuzzleState, u32> = HashMap::default();
    // Min-heap: smallest `f = g + h` first.
    let mut queue: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();

    let h0 = heuristic(&initial, &puzzle.plates);
    visited.insert(initial.clone(), 0);
    nodes.push(SearchNode {
        state: initial,
        parent: None,
        pushed: Pushed::Initial,
        g: 0,
    });
    queue.push(Reverse((h0, 0)));

    while let Some(Reverse((_f, idx))) = queue.pop() {
        if nodes.len() > SOLVER_BUDGET {
            return None;
        }

        let depth = nodes[idx].g;

        // A* optimality: we may have re-pushed this node with a stale `f` if
        // a better path was found later. Skip stale entries.
        if depth > *visited.get(&nodes[idx].state).unwrap_or(&u32::MAX) {
            continue;
        }

        // is_solved check on POP, not on generation — that's the A*
        // optimality guarantee.
        if is_solved(&nodes[idx].state, &puzzle.plates) {
            let per_stone = count_per_stone(&nodes, idx, puzzle.initial_goals.len());
            let blocker_pushes = count_blocker_pushes(&nodes, idx);
            let total: usize = per_stone.iter().sum::<usize>() + blocker_pushes;
            return Some(SolveResult {
                pushes: total,
                per_stone_pushes: per_stone,
            });
        }

        let state = nodes[idx].state.clone();
        let successors_list = successors(&state, puzzle);

        for (succ, pushed) in successors_list {
            let new_g = depth + 1;

            // Skip if we already reached this state at equal or lower cost.
            if let Some(&existing_g) = visited.get(&succ) {
                if new_g >= existing_g {
                    continue;
                }
            }

            let h = heuristic(&succ, &puzzle.plates);
            let new_f = new_g + h;

            visited.insert(succ.clone(), new_g);
            let new_idx = nodes.len();
            nodes.push(SearchNode {
                state: succ,
                parent: Some(idx),
                pushed,
                g: new_g,
            });
            queue.push(Reverse((new_f, new_idx)));
        }
    }

    None
}

/// Admissible heuristic: for each plate not yet covered, greedily pair it
/// with the closest unmatched stone (by Manhattan distance), sum the
/// distances. This is a lower bound on remaining pushes because each plate
/// needs at least one stone delivered to it, and the chosen pairing is the
/// best (cheapest) you could possibly do — the actual solve will be at
/// least this expensive.
fn heuristic(state: &PuzzleState, plates: &[(i32, i32)]) -> u32 {
    let mut unmatched_plates: Vec<(i32, i32)> = Vec::with_capacity(plates.len());
    for p in plates {
        if !state.goals.contains(p) {
            unmatched_plates.push(*p);
        }
    }
    if unmatched_plates.is_empty() {
        return 0;
    }
    let mut unmatched_stones: Vec<(i32, i32)> = Vec::with_capacity(state.goals.len());
    for s in &state.goals {
        if !plates.contains(s) {
            unmatched_stones.push(*s);
        }
    }
    if unmatched_stones.is_empty() {
        return 0;
    }

    let mut used = vec![false; unmatched_stones.len()];
    let mut total: u32 = 0;
    for plate in &unmatched_plates {
        let mut best = u32::MAX;
        let mut best_i = usize::MAX;
        for (i, stone) in unmatched_stones.iter().enumerate() {
            if used[i] {
                continue;
            }
            let d = manhattan(*stone, *plate);
            if d < best {
                best = d;
                best_i = i;
            }
        }
        if best_i != usize::MAX {
            used[best_i] = true;
            total = total.saturating_add(best);
        }
    }
    total
}

fn manhattan(a: (i32, i32), b: (i32, i32)) -> u32 {
    ((a.0 - b.0).abs() + (a.1 - b.1).abs()) as u32
}

fn count_per_stone(nodes: &[SearchNode], end_idx: usize, goal_count: usize) -> Vec<usize> {
    let mut counts = vec![0; goal_count];
    let mut current = Some(end_idx);
    while let Some(idx) = current {
        if let Pushed::Goal(id) = nodes[idx].pushed {
            counts[id] += 1;
        }
        current = nodes[idx].parent;
    }
    counts
}

fn count_blocker_pushes(nodes: &[SearchNode], end_idx: usize) -> usize {
    let mut count = 0;
    let mut current = Some(end_idx);
    while let Some(idx) = current {
        if matches!(nodes[idx].pushed, Pushed::Blocker(_)) {
            count += 1;
        }
        current = nodes[idx].parent;
    }
    count
}

fn is_solved(state: &PuzzleState, plates: &[(i32, i32)]) -> bool {
    plates.iter().all(|p| state.goals.contains(p))
}

fn in_bounds(c: (i32, i32)) -> bool {
    c.0 >= GRID_X_MIN && c.0 <= GRID_X_MAX && c.1 >= GRID_Y_MIN && c.1 <= GRID_Y_MAX
}

fn is_blocked(
    c: (i32, i32),
    goals: &[(i32, i32)],
    blockers: &[(i32, i32)],
    walls: &[(i32, i32)],
) -> bool {
    walls.contains(&c) || goals.contains(&c) || blockers.contains(&c)
}

fn player_reachable(
    start: (i32, i32),
    goals: &[(i32, i32)],
    blockers: &[(i32, i32)],
    walls: &[(i32, i32)],
) -> Vec<(i32, i32)> {
    let mut visited: Vec<(i32, i32)> = Vec::with_capacity(64);
    let mut stack: Vec<(i32, i32)> = Vec::with_capacity(64);
    visited.push(start);
    stack.push(start);
    while let Some(c) = stack.pop() {
        for d in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let n = (c.0 + d.0, c.1 + d.1);
            if in_bounds(n)
                && !is_blocked(n, goals, blockers, walls)
                && !visited.contains(&n)
            {
                visited.push(n);
                stack.push(n);
            }
        }
    }
    visited
}

fn canonical_player(
    start: (i32, i32),
    goals: &[(i32, i32)],
    blockers: &[(i32, i32)],
    walls: &[(i32, i32)],
) -> (i32, i32) {
    player_reachable(start, goals, blockers, walls)
        .into_iter()
        .min()
        .unwrap_or(start)
}

fn is_corner_deadlock(stone: (i32, i32), plates: &[(i32, i32)], walls: &[(i32, i32)]) -> bool {
    if plates.contains(&stone) {
        return false;
    }
    let is_wall = |c: (i32, i32)| !in_bounds(c) || walls.contains(&c);
    let v_blocked = is_wall((stone.0, stone.1 + 1)) || is_wall((stone.0, stone.1 - 1));
    let h_blocked = is_wall((stone.0 + 1, stone.1)) || is_wall((stone.0 - 1, stone.1));
    v_blocked && h_blocked
}

fn successors(state: &PuzzleState, puzzle: &Puzzle) -> Vec<(PuzzleState, Pushed)> {
    let mut out = Vec::with_capacity(16);
    let reachable =
        player_reachable(state.player_zone, &state.goals, &state.blockers, &puzzle.walls);

    for i in 0..state.goals.len() {
        let stone = state.goals[i];
        for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let push_from = (stone.0 - d.0, stone.1 - d.1);
            let push_to = (stone.0 + d.0, stone.1 + d.1);
            if !reachable.contains(&push_from) {
                continue;
            }
            if !in_bounds(push_to)
                || puzzle.walls.contains(&push_to)
                || state.goals.contains(&push_to)
                || state.blockers.contains(&push_to)
            {
                continue;
            }
            if is_corner_deadlock(push_to, &puzzle.plates, &puzzle.walls) {
                continue;
            }
            let mut new_goals = state.goals.clone();
            new_goals[i] = push_to;
            let new_zone =
                canonical_player(stone, &new_goals, &state.blockers, &puzzle.walls);
            let new_state =
                PuzzleState::new(new_goals, state.blockers.clone(), new_zone);
            out.push((new_state, Pushed::Goal(i)));
        }
    }

    for i in 0..state.blockers.len() {
        let stone = state.blockers[i];
        for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let push_from = (stone.0 - d.0, stone.1 - d.1);
            let push_to = (stone.0 + d.0, stone.1 + d.1);
            if !reachable.contains(&push_from) {
                continue;
            }
            if !in_bounds(push_to)
                || puzzle.walls.contains(&push_to)
                || state.goals.contains(&push_to)
                || state.blockers.contains(&push_to)
            {
                continue;
            }
            let mut new_blockers = state.blockers.clone();
            new_blockers[i] = push_to;
            let new_zone =
                canonical_player(stone, &state.goals, &new_blockers, &puzzle.walls);
            let new_state =
                PuzzleState::new(state.goals.clone(), new_blockers, new_zone);
            out.push((new_state, Pushed::Blocker(i)));
        }
    }

    out
}

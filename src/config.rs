//! Tunable game constants. Adjust here to change feel without hunting through
//! systems.

pub const TILE: f32 = 48.0;
pub const PLAYER_SPEED: f32 = 220.0;

// AABB half-extents used for player/wall/block collision.
// Player is smaller than the tile so it can squeeze through 1-tile gaps with
// margin to spare (PLAYER_HALF + WALL_HALF = 0.85·TILE < TILE).
pub const PLAYER_HALF: f32 = TILE * 0.35;
pub const BLOCK_HALF: f32 = TILE * 0.46;
pub const WALL_HALF: f32 = TILE * 0.5;

/// Seconds the player must lean against a block before it shunts forward.
pub const PUSH_CHARGE_TIME: f32 = 0.15;
/// Exponential rate (1/s) for the block glide toward its grid target. High
/// makes the post-charge motion read as a snap (~14 ms half-life at 50);
/// the small charge lean still tracks tightly since it only has to follow
/// a few pixels of motion per second.
pub const BLOCK_GLIDE_RATE: f32 = 50.0;
/// Pixels of visible "lean" the block accumulates as the charge builds. The
/// lean scales linearly with charge progress (0 → this), clears the instant
/// the charge fires (the glide then carries the block to the next cell), or
/// springs back if the player lets go. Small enough that the slight overlap
/// with the wall it's pressing against reads as effort, not as clipping.
pub const PUSH_CHARGE_OFFSET: f32 = 5.0;

// Interior grid extent. 15 × 12 = 5 × 4 templates. The room is sized for
// puzzles that fill it — per-stone push counts include retracing, so a
// stone needing 20 pushes doesn't need 20 cells of straight-line distance.
pub const GRID_X_MIN: i32 = -7;
pub const GRID_X_MAX: i32 = 7;
pub const GRID_Y_MIN: i32 = -6;
pub const GRID_Y_MAX: i32 = 5;

/// Reverse-Sokoban random-walk length used to scramble each puzzle. Higher
/// scrambles displace stones further from their goal plates, giving more
/// candidates that pass the per-stone push-count check.
pub const SCRAMBLE_STEPS: u32 = 10000;

/// Tiered generation targets: `(attempts, min_pushes_per_block)`. The check
/// is **per-stone**, not summed: every goal stone must be pushed at least
/// `min_pushes_per_block` times in the solver's optimal solution (retraces
/// included). A 3-stone puzzle at 20-per-stone = 60+ pushes total minimum.
///
/// **Hard floor: 20**. The lowest tier is 20. If every attempt across every
/// tier fails to meet that, `generate_layout` returns None and the runtime
/// keeps the current puzzle while showing a "generation failed" message —
/// puzzles below 20 are never returned.
///
/// Higher tiers (35, 25) are aspirational — most candidates will fail them
/// and fall through. The 300 attempts at tier 20 are what actually carry
/// the load; with random scramble the success rate at 20 is low and we
/// need volume to find one.
pub const GEN_TIERS_PER_BLOCK: &[(u32, usize)] = &[(5, 35), (15, 25), (300, 20)];

/// Maximum unique states the BFS solver will explore per candidate. Smaller
/// than before — the solver is now informational (computes the actual total
/// push count for HUD display) rather than the gatekeeper. If it gives up,
/// we still accept the layout based on the per-stone check.
pub const SOLVER_BUDGET: usize = 10000;

/// Hard floor: any returned layout must beat this per-stone push count.
/// Currently equals the lowest tier in GEN_TIERS_PER_BLOCK. If the generator
/// can't find one, it returns None (no fallback below this).
pub const ABSOLUTE_FLOOR_PER_STONE: usize = 20;

// Maximum attempts to regenerate the room from templates if the resulting
// wall layout fails the quality filters (disconnected, 4×3 open region).
pub const MAX_ROOM_ATTEMPTS: u32 = 100;

// Bowls (sunken regions) are disabled for now. Infrastructure is kept (Bowl
// component, BowlMap resource, trap rule in process_push_charge) so we can
// re-enable later with smarter bowl shapes — set BOWL_COUNT_MAX back to 2.
pub const BOWL_COUNT_MIN: u32 = 0;
pub const BOWL_COUNT_MAX: u32 = 1; // exclusive — 0 bowls per puzzle
pub const BOWL_SIZE_MIN: i32 = 3;
pub const BOWL_SIZE_MAX: i32 = 5;

// Stone counts. Goal stones (count = plate count) must land on plates. Blocker
// stones are pushable obstacles that do NOT satisfy plates — they exist to be
// in the way and force ordering decisions.
pub const PLATE_COUNT_MIN: u32 = 2;
pub const PLATE_COUNT_MAX: u32 = 4; // exclusive — so 2..=3 plates (== goal stones)
pub const BLOCKER_COUNT_MIN: u32 = 1;
pub const BLOCKER_COUNT_MAX: u32 = 4; // exclusive — so 1..=3 blocker stones

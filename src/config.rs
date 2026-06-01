//! Tunable game constants. Adjust here to change feel without hunting through
//! systems.

pub const TILE: f32 = 48.0;

// Sprite half-extents. The player is drawn smaller than a tile so it reads as
// sitting inside its cell with margin around it.
pub const PLAYER_HALF: f32 = TILE * 0.35;
pub const BLOCK_HALF: f32 = TILE * 0.46;

/// Exponential rate (1/s) at which a grid mover (player or block) eases toward
/// its target cell. High enough that a step reads as a quick glide (~14 ms
/// half-life at 50) rather than a teleport; when a direction is held, the next
/// step fires as soon as the glide settles.
pub const BLOCK_GLIDE_RATE: f32 = 50.0;

// Interior grid extent (15 × 12). The composer carves the playable shape out
// of this box: every interior cell the active gate doesn't mark as floor
// becomes a wall. Used by the gate parser, the solver, and the border-wall
// spawn loop.
pub const GRID_X_MIN: i32 = -7;
pub const GRID_X_MAX: i32 = 7;
pub const GRID_Y_MIN: i32 = -6;
pub const GRID_Y_MAX: i32 = 5;

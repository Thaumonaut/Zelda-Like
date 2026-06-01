//! Grid-locked, tap-to-step player movement.
//!
//! Each press of a cardinal direction steps the player exactly one tile, as
//! long as the player has finished gliding into its current tile. Stepping
//! into a pushable block shoves it one tile if the cell beyond is clear (the
//! Sokoban rule). Holding a direction auto-repeats: a fresh step fires every
//! time the glide settles, so crossing open ground stays brisk without a
//! separate repeat timer.
//!
//! Movement is resolved at the cell level — a step is validated against walls
//! and blocks *before* it commits — so the player can never overlap geometry
//! and no continuous collision pass is needed. `animate_grid_movers` eases the
//! visible translation toward each mover's logical target cell.

use bevy::prelude::*;

use crate::components::*;
use crate::config::*;
use crate::resources::*;

/// Distance (px) within which a mover counts as "settled" on its target cell.
/// Player input is only accepted while the player is settled.
const SETTLE_EPS: f32 = 0.75;

pub fn player_step(
    keys: Res<Input<KeyCode>>,
    bowl_map: Res<BowlMap>,
    walls: Query<&Transform, (With<Wall>, Without<Pushable>, Without<Player>)>,
    mut blocks: Query<(Entity, &mut GridTarget), (With<Pushable>, Without<Player>)>,
    mut player_q: Query<(&Transform, &mut GridTarget), (With<Player>, Without<Pushable>)>,
) {
    let Ok((p_tf, mut p_target)) = player_q.get_single_mut() else {
        return;
    };

    // Accept a step only once the player has glided onto its target cell.
    // This is also what gives hold-to-repeat its cadence: a held key fires one
    // step per settle, never mid-glide.
    if p_tf.translation.truncate().distance(p_target.0) > SETTLE_EPS {
        return;
    }

    let dir = pressed_direction(&keys);
    if dir == IVec2::ZERO {
        return;
    }

    let cur = vec2_to_cell(p_target.0);
    let next = (cur.0 + dir.x, cur.1 + dir.y);

    // A wall (including the border and the interior fill) blocks outright.
    if cell_has_wall(next, &walls) {
        return;
    }

    // Snapshot block cells so we can test occupancy before mutating.
    let block_cells: Vec<(Entity, (i32, i32))> =
        blocks.iter().map(|(e, gt)| (e, vec2_to_cell(gt.0))).collect();
    let block_here = block_cells
        .iter()
        .find(|(_, c)| *c == next)
        .map(|(e, _)| *e);

    match block_here {
        Some(block_e) => {
            // Pushing: the cell beyond the block must be free and bowl-legal.
            let beyond = (next.0 + dir.x, next.1 + dir.y);
            if cell_has_wall(beyond, &walls) {
                return;
            }
            if block_cells.iter().any(|(_, c)| *c == beyond) {
                return;
            }
            if !bowl_allows(next, beyond, &bowl_map) {
                return;
            }
            if let Ok((_, mut bt)) = blocks.get_mut(block_e) {
                bt.0 = cell_to_world(beyond);
            }
            p_target.0 = cell_to_world(next);
        }
        None => {
            // Empty floor: just step in.
            p_target.0 = cell_to_world(next);
        }
    }
}

/// First pressed cardinal direction, vertical taking priority over horizontal
/// when two axes are held. Returns `IVec2::ZERO` when nothing is pressed.
fn pressed_direction(keys: &Input<KeyCode>) -> IVec2 {
    if keys.pressed(KeyCode::W) || keys.pressed(KeyCode::Up) {
        IVec2::new(0, 1)
    } else if keys.pressed(KeyCode::S) || keys.pressed(KeyCode::Down) {
        IVec2::new(0, -1)
    } else if keys.pressed(KeyCode::A) || keys.pressed(KeyCode::Left) {
        IVec2::new(-1, 0)
    } else if keys.pressed(KeyCode::D) || keys.pressed(KeyCode::Right) {
        IVec2::new(1, 0)
    } else {
        IVec2::ZERO
    }
}

fn vec2_to_cell(v: Vec2) -> (i32, i32) {
    ((v.x / TILE).round() as i32, (v.y / TILE).round() as i32)
}

fn cell_to_world(c: (i32, i32)) -> Vec2 {
    Vec2::new(c.0 as f32 * TILE, c.1 as f32 * TILE)
}

fn cell_has_wall(
    cell: (i32, i32),
    walls: &Query<&Transform, (With<Wall>, Without<Pushable>, Without<Player>)>,
) -> bool {
    walls
        .iter()
        .any(|w| vec2_to_cell(w.translation.truncate()) == cell)
}

/// Trap-bowl rule for a block moving `from` → `to`:
///   outside → outside     OK        bowl X → same bowl X   OK
///   outside → bowl X      OK        bowl X → outside       REFUSED
///                                   bowl X → bowl Y        REFUSED
fn bowl_allows(from: (i32, i32), to: (i32, i32), bowl_map: &BowlMap) -> bool {
    let cur = bowl_map.cells.get(&from).copied();
    let nxt = bowl_map.cells.get(&to).copied();
    match (cur, nxt) {
        (None, None) => true,
        (None, Some(_)) => true,
        (Some(x), Some(y)) if x == y => true,
        _ => false,
    }
}

/// Ease every grid mover (the player and all pushable blocks) toward its
/// logical target cell. Snaps when within half a pixel so "settled" is exact.
pub fn animate_grid_movers(time: Res<Time>, mut q: Query<(&mut Transform, &GridTarget)>) {
    let alpha = 1.0 - (-BLOCK_GLIDE_RATE * time.delta_seconds()).exp();
    for (mut t, target) in q.iter_mut() {
        let cur = t.translation.truncate();
        if cur.distance_squared(target.0) < 0.25 {
            t.translation.x = target.0.x;
            t.translation.y = target.0.y;
            continue;
        }
        t.translation.x = cur.x + (target.0.x - cur.x) * alpha;
        t.translation.y = cur.y + (target.0.y - cur.y) * alpha;
    }
}

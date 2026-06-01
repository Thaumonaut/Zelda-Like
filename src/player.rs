//! Player movement + the charged-push pipeline.
//!
//! Pushables act as walls during the charge — the player can never penetrate
//! one. Walking straight into a block (cardinal input only) starts a charge;
//! when the timer crosses PUSH_CHARGE_TIME the block's grid target jumps one
//! tile and `animate_blocks` glides the translation toward it. Bowls confine
//! blocks to their starting region; pushes across bowl boundaries are refused.

use bevy::prelude::*;

use crate::components::*;
use crate::config::*;
use crate::resources::*;

pub fn player_movement(
    keys: Res<Input<KeyCode>>,
    time: Res<Time>,
    walls: Query<&Transform, (With<Wall>, Without<Player>, Without<Pushable>)>,
    blocks: Query<
        (Entity, &Transform, &GridTarget),
        (With<Pushable>, Without<Player>, Without<Wall>),
    >,
    mut player_q: Query<&mut Transform, (With<Player>, Without<Wall>, Without<Pushable>)>,
    mut push_state: ResMut<PushState>,
) {
    let Ok(mut t) = player_q.get_single_mut() else {
        push_state.clear();
        return;
    };

    let mut intent_x = 0i32;
    let mut intent_y = 0i32;
    if keys.pressed(KeyCode::W) || keys.pressed(KeyCode::Up) {
        intent_y += 1;
    }
    if keys.pressed(KeyCode::S) || keys.pressed(KeyCode::Down) {
        intent_y -= 1;
    }
    if keys.pressed(KeyCode::A) || keys.pressed(KeyCode::Left) {
        intent_x -= 1;
    }
    if keys.pressed(KeyCode::D) || keys.pressed(KeyCode::Right) {
        intent_x += 1;
    }

    if intent_x == 0 && intent_y == 0 {
        push_state.clear();
        return;
    }

    let mag = ((intent_x * intent_x + intent_y * intent_y) as f32).sqrt();
    let dx = intent_x as f32 / mag * PLAYER_SPEED * time.delta_seconds();
    let dy = intent_y as f32 / mag * PLAYER_SPEED * time.delta_seconds();

    let mut blocked_on_x: Option<Entity> = None;
    let mut blocked_on_y: Option<Entity> = None;

    if dx != 0.0 {
        t.translation.x += dx;
        if hits_any_wall(t.translation.truncate(), PLAYER_HALF, &walls) {
            t.translation.x -= dx;
        } else if let Some(e) = first_block_overlap(t.translation.truncate(), &blocks) {
            t.translation.x -= dx;
            blocked_on_x = Some(e);
        }
    }
    if dy != 0.0 {
        t.translation.y += dy;
        if hits_any_wall(t.translation.truncate(), PLAYER_HALF, &walls) {
            t.translation.y -= dy;
        } else if let Some(e) = first_block_overlap(t.translation.truncate(), &blocks) {
            t.translation.y -= dy;
            blocked_on_y = Some(e);
        }
    }

    // Charge only on pure cardinal input. Diagonals slide past blocks.
    let cardinal = (intent_x == 0) != (intent_y == 0);
    let (target, dir) = if !cardinal {
        (None, IVec2::ZERO)
    } else if intent_x != 0 {
        (blocked_on_x, IVec2::new(intent_x, 0))
    } else {
        (blocked_on_y, IVec2::new(0, intent_y))
    };

    match target {
        Some(entity) => {
            if push_state.target != Some(entity) || push_state.dir != dir {
                push_state.target = Some(entity);
                push_state.dir = dir;
                push_state.charge = 0.0;
            }
        }
        None => push_state.clear(),
    }
}

fn hits_any_wall(
    pos: Vec2,
    half: f32,
    walls: &Query<&Transform, (With<Wall>, Without<Player>, Without<Pushable>)>,
) -> bool {
    let extent = half + WALL_HALF;
    walls.iter().any(|w| {
        (pos.x - w.translation.x).abs() < extent
            && (pos.y - w.translation.y).abs() < extent
    })
}

/// Player-vs-block AABB overlap, treating the block as occupying *both* its
/// visual position (translation, which includes the charge lean and any glide
/// in progress) AND its logical position (grid target). The logical check
/// stops the player from drifting forward into the gap the lean opens up;
/// the visual check stops the player from walking through the block while
/// it's mid-glide.
fn first_block_overlap(
    pos: Vec2,
    blocks: &Query<
        (Entity, &Transform, &GridTarget),
        (With<Pushable>, Without<Player>, Without<Wall>),
    >,
) -> Option<Entity> {
    let extent = PLAYER_HALF + BLOCK_HALF;
    blocks.iter().find_map(|(e, t, gt)| {
        let dvx = pos.x - t.translation.x;
        let dvy = pos.y - t.translation.y;
        let dgx = pos.x - gt.0.x;
        let dgy = pos.y - gt.0.y;
        let hit_visual = dvx.abs() < extent && dvy.abs() < extent;
        let hit_grid = dgx.abs() < extent && dgy.abs() < extent;
        (hit_visual || hit_grid).then_some(e)
    })
}

pub fn process_push_charge(
    time: Res<Time>,
    mut push_state: ResMut<PushState>,
    walls: Query<&Transform, (With<Wall>, Without<Pushable>)>,
    bowl_map: Res<BowlMap>,
    mut block_q: Query<(Entity, &Transform, &mut GridTarget), With<Pushable>>,
) {
    let Some(target_entity) = push_state.target else {
        return;
    };

    push_state.charge += time.delta_seconds();
    if push_state.charge < PUSH_CHARGE_TIME {
        return;
    }

    // Snapshot every block's grid target — that's its *logical* cell. Use
    // grid targets (not translations) so a block heading toward cell X
    // reserves X for itself even mid-glide.
    let positions: Vec<(Entity, Vec2)> = block_q
        .iter()
        .map(|(e, _, gt)| (e, gt.0))
        .collect();
    let Ok((_, _, mut grid_target)) = block_q.get_mut(target_entity) else {
        push_state.clear();
        return;
    };

    let dir = Vec2::new(push_state.dir.x as f32, push_state.dir.y as f32);
    let next = grid_target.0 + dir * TILE;
    let cur_cell = vec2_to_cell(grid_target.0);
    let next_cell = vec2_to_cell(next);

    let bw_extent = BLOCK_HALF + WALL_HALF;
    let bb_extent = BLOCK_HALF * 2.0;
    let into_wall = walls.iter().any(|w| {
        (next.x - w.translation.x).abs() < bw_extent
            && (next.y - w.translation.y).abs() < bw_extent
    });
    let into_block = positions.iter().any(|(e, p)| {
        *e != target_entity
            && (next.x - p.x).abs() < bb_extent
            && (next.y - p.y).abs() < bb_extent
    });
    // Trap-bowl rule:
    //   outside → outside        OK
    //   outside → bowl X         OK (entering the trap)
    //   bowl X  → same bowl X    OK (moving within)
    //   bowl X  → outside        REFUSED (no exit)
    //   bowl X  → bowl Y         REFUSED (no crossing)
    let cur_region = bowl_map.cells.get(&cur_cell).copied();
    let next_region = bowl_map.cells.get(&next_cell).copied();
    let bowl_blocked = match (cur_region, next_region) {
        (None, None) => false,
        (None, Some(_)) => false,
        (Some(x), Some(y)) if x == y => false,
        _ => true,
    };

    if into_wall || into_block || bowl_blocked {
        push_state.charge = PUSH_CHARGE_TIME;
        return;
    }

    grid_target.0 = next;
    push_state.charge = 0.0;
}

fn vec2_to_cell(v: Vec2) -> (i32, i32) {
    ((v.x / TILE).round() as i32, (v.y / TILE).round() as i32)
}

pub fn animate_blocks(
    time: Res<Time>,
    push_state: Res<PushState>,
    mut q: Query<(Entity, &mut Transform, &GridTarget), With<Pushable>>,
) {
    let alpha = 1.0 - (-BLOCK_GLIDE_RATE * time.delta_seconds()).exp();
    for (entity, mut t, target) in q.iter_mut() {
        // The block currently being charged leans toward its push direction
        // as a visible windup — small offset proportional to charge progress.
        // When the charge fires the offset resets to 0 and the lerp glides
        // the block forward into the new grid cell; when the player releases
        // it springs back to its current cell.
        let visual_target = if push_state.target == Some(entity) {
            let progress = (push_state.charge / PUSH_CHARGE_TIME).clamp(0.0, 1.0);
            let dir = Vec2::new(push_state.dir.x as f32, push_state.dir.y as f32);
            target.0 + dir * (progress * PUSH_CHARGE_OFFSET)
        } else {
            target.0
        };

        let cur = t.translation.truncate();
        if cur.distance_squared(visual_target) < 0.25 {
            t.translation.x = visual_target.x;
            t.translation.y = visual_target.y;
            continue;
        }
        t.translation.x = cur.x + (visual_target.x - cur.x) * alpha;
        t.translation.y = cur.y + (visual_target.y - cur.y) * alpha;
    }
}

//! Pressure-plate detection, victory pickup, and puzzle reset.

use bevy::prelude::*;

use crate::components::*;
use crate::config::*;
use crate::generator::{generate_layout, next_seed};
use crate::resources::*;
use crate::spawn::{apply_generated_layout, grid};

/// A plate is "activated" while a Stone overlaps it. Re-evaluated each frame
/// so plates release if a stone is later pushed off.
pub fn update_pressure_plates(
    mut reactions: ResMut<Reactions>,
    goal_q: Query<&Transform, With<GoalStone>>,
    mut plate_q: Query<(&mut PressurePlate, &Transform, &mut Sprite)>,
) {
    let mut active = 0u32;
    for (mut plate, plate_t, mut sprite) in plate_q.iter_mut() {
        // Only *goal* stones satisfy plates — blockers on a plate do nothing.
        let on = goal_q
            .iter()
            .any(|s| s.translation.distance(plate_t.translation) < TILE * 0.5);
        if plate.activated != on {
            plate.activated = on;
            sprite.color = if on {
                Color::rgb(0.30, 0.85, 0.45)
            } else {
                Color::rgb(0.35, 0.30, 0.25)
            };
        }
        if on {
            active += 1;
        }
    }
    if reactions.plates_active != active {
        reactions.plates_active = active;
    }
}

/// Spawn the victory pickup once the required number of plates are weighted.
/// Latches `victory_spawned` so the pickup persists if a plate later releases
/// — opening the door is a one-shot gate fire, not a sustained condition.
pub fn spawn_victory_item(
    mut commands: Commands,
    mut game: ResMut<GameState>,
    reactions: Res<Reactions>,
) {
    if game.victory_spawned || game.won {
        return;
    }
    if reactions.plates_total == 0 || reactions.plates_active < reactions.plates_total {
        return;
    }

    let (gx, gy) = game.victory_pos;
    let mut t = Transform::from_translation(grid(gx, gy));
    t.translation.z = 0.7;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(1.0, 0.85, 0.25),
                custom_size: Some(Vec2::splat(TILE * 0.55)),
                ..default()
            },
            transform: t,
            ..default()
        },
        VictoryItem,
        PuzzleEntity,
    ));
    game.victory_spawned = true;
}

pub fn pickup_victory_item(
    mut commands: Commands,
    mut game: ResMut<GameState>,
    player_q: Query<&Transform, With<Player>>,
    item_q: Query<(Entity, &Transform), With<VictoryItem>>,
) {
    let Ok(player_t) = player_q.get_single() else {
        return;
    };
    for (e, t) in item_q.iter() {
        if t.translation.distance(player_t.translation) < TILE * 0.55 {
            commands.entity(e).despawn();
            game.won = true;
        }
    }
}

/// Win condition for composed (gate) puzzles. Two motif families, two checks:
/// single-main-block gates win when the main block rests on the main goal;
/// multi-goal gates win when every plate is covered by a goal stone. Runs after
/// `update_pressure_plates` so `plates_active` is current.
pub fn check_main_goal(
    mut game: ResMut<GameState>,
    reactions: Res<Reactions>,
    main_q: Query<&Transform, With<MainBlock>>,
    goal_q: Query<&Transform, With<MainGoal>>,
) {
    if game.won {
        return;
    }
    // Single-main-block motifs (push the main block onto its goal tile).
    if let (Ok(block), Ok(goal)) = (main_q.get_single(), goal_q.get_single()) {
        if block.translation.distance(goal.translation) < TILE * 0.5 {
            game.won = true;
            return;
        }
    }
    // Multi-goal motifs (every plate covered).
    if reactions.plates_total > 0 && reactions.plates_active >= reactions.plates_total {
        game.won = true;
    }
}

pub fn request_reset(keys: Res<Input<KeyCode>>, mut ev: EventWriter<ResetPuzzleEvent>) {
    if keys.just_pressed(KeyCode::R) {
        ev.send(ResetPuzzleEvent);
    }
}

/// First half of "next puzzle": queue a generation request. The existing
/// puzzle (if any) STAYS on screen — the loading HUD overlays it. If
/// generation fails, the player still has something to interact with.
pub fn apply_reset_start(
    mut ev: EventReader<ResetPuzzleEvent>,
    mut pending: ResMut<PendingGeneration>,
    mut game: ResMut<GameState>,
    time: Res<Time>,
) {
    if ev.read().next().is_none() {
        return;
    }
    // Ignore stacked requests while a generation is already in flight.
    if pending.seed.is_some() {
        return;
    }
    let next_reset = game.reset_count + 1;
    let seed = next_seed(next_reset, time.elapsed().as_nanos() as u64);
    pending.seed = Some(seed);
    pending.frames_waited = 0;
    // Clear any prior failure flag — the new attempt may succeed.
    game.generation_failed = false;
}

/// Second half: after the loading HUD has had a frame to render, actually
/// run the solver-backed generator. On success: despawn the old puzzle,
/// reset volatile game state, spawn the new puzzle, cache the layout for
/// the Reset button. On failure (no layout cleared the 20-per-stone floor):
/// keep the old puzzle in place and raise the generation_failed flag so
/// the HUD surfaces the error.
pub fn apply_reset_finish(
    mut commands: Commands,
    puzzle_q: Query<Entity, With<PuzzleEntity>>,
    mut reactions: ResMut<Reactions>,
    mut game: ResMut<GameState>,
    mut bowl_map: ResMut<BowlMap>,
    mut pending: ResMut<PendingGeneration>,
    mut current: ResMut<CurrentPuzzle>,
) {
    let Some(seed) = pending.seed else {
        return;
    };
    if pending.frames_waited < 1 {
        pending.frames_waited += 1;
        return;
    }

    match generate_layout(seed) {
        Some(layout) => {
            for e in puzzle_q.iter() {
                commands.entity(e).despawn_recursive();
            }
            let next_reset = game.reset_count + 1;
            *game = GameState {
                reset_count: next_reset,
                ..Default::default()
            };
            reactions.plates_active = 0;
            reactions.plates_total = 0;
            apply_generated_layout(
                &mut commands,
                &mut reactions,
                &mut game,
                &mut bowl_map,
                &layout,
            );
            current.layout = Some(layout);
        }
        None => {
            game.generation_failed = true;
        }
    }

    pending.seed = None;
    pending.frames_waited = 0;
}

/// "Reset" button handler: re-spawn the current puzzle from the cached
/// layout. No solver runs, no generation — fast. Plate state, victory
/// flag, etc. all reset; reset_count is preserved.
pub fn reset_current_puzzle(
    mut commands: Commands,
    mut ev: EventReader<RetryPuzzleEvent>,
    puzzle_q: Query<Entity, With<PuzzleEntity>>,
    current: Res<CurrentPuzzle>,
    mut reactions: ResMut<Reactions>,
    mut game: ResMut<GameState>,
    mut bowl_map: ResMut<BowlMap>,
) {
    if ev.read().next().is_none() {
        return;
    }
    let Some(layout) = current.layout.as_ref() else {
        return;
    };
    for e in puzzle_q.iter() {
        commands.entity(e).despawn_recursive();
    }
    game.won = false;
    game.victory_spawned = false;
    reactions.plates_active = 0;
    apply_generated_layout(
        &mut commands,
        &mut reactions,
        &mut game,
        &mut bowl_map,
        layout,
    );
}

/// UI button click handler. The "Reset" button fires `RetryPuzzleEvent` (fast
/// re-spawn of current puzzle). The "Next" button fires `ResetPuzzleEvent`
/// (full solver-backed regeneration).
pub fn button_interaction(
    mut reset_q: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<ResetButton>, Without<NextButton>),
    >,
    mut next_q: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<NextButton>, Without<ResetButton>),
    >,
    mut retry_ev: EventWriter<RetryPuzzleEvent>,
    mut next_ev: EventWriter<ResetPuzzleEvent>,
) {
    const IDLE: Color = Color::rgb(0.22, 0.22, 0.30);
    const HOVER: Color = Color::rgb(0.36, 0.36, 0.46);
    const PRESS: Color = Color::rgb(0.55, 0.55, 0.65);

    for (interaction, mut bg) in reset_q.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                *bg = PRESS.into();
                retry_ev.send(RetryPuzzleEvent);
            }
            Interaction::Hovered => *bg = HOVER.into(),
            Interaction::None => *bg = IDLE.into(),
        }
    }
    for (interaction, mut bg) in next_q.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                *bg = PRESS.into();
                next_ev.send(ResetPuzzleEvent);
            }
            Interaction::Hovered => *bg = HOVER.into(),
            Interaction::None => *bg = IDLE.into(),
        }
    }
}

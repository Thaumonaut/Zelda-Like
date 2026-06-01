//! Entity factories and the once-per-puzzle setup pipeline.

use bevy::prelude::*;

use crate::components::*;
use crate::config::*;
use crate::generator::{next_seed, GeneratedLayout};
use crate::resources::*;

pub fn setup(mut commands: Commands, mut pending: ResMut<PendingGeneration>) {
    commands.spawn(Camera2dBundle::default());
    spawn_hud(&mut commands);
    // Queue the first puzzle through the same loading-state path as resets,
    // so the player sees "Generating…" on initial load instead of a blank
    // canvas while the solver runs.
    pending.seed = Some(next_seed(0, 0));
    pending.frames_waited = 0;
}

pub fn spawn_hud(commands: &mut Commands) {
    commands.spawn((
        TextBundle::from_section(
            "",
            TextStyle {
                font_size: 18.0,
                color: Color::WHITE,
                ..default()
            },
        )
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        }),
        StatusText,
    ));

    commands
        .spawn(NodeBundle {
            style: Style {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                TextBundle::from_section(
                    "",
                    TextStyle {
                        font_size: 42.0,
                        color: Color::rgb(1.0, 0.95, 0.4),
                        ..default()
                    },
                )
                .with_text_alignment(TextAlignment::Center),
                VictoryText,
            ));
        });

    // UI buttons in the top-right corner. "Reset" rolls the current puzzle
    // back to its initial state (no solver run, instant). "Next" generates
    // a brand-new puzzle (kicks off the multi-second solver pipeline).
    spawn_action_button(commands, "Reset", 130.0, ResetButton);
    spawn_action_button(commands, "Next", 12.0, NextButton);
}

fn spawn_action_button<C: Component>(
    commands: &mut Commands,
    label: &str,
    right_px: f32,
    marker: C,
) {
    commands
        .spawn((
            ButtonBundle {
                style: Style {
                    position_type: PositionType::Absolute,
                    top: Val::Px(12.0),
                    right: Val::Px(right_px),
                    width: Val::Px(110.0),
                    height: Val::Px(38.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                background_color: Color::rgb(0.22, 0.22, 0.30).into(),
                ..default()
            },
            marker,
        ))
        .with_children(|p| {
            p.spawn(TextBundle::from_section(
                label,
                TextStyle {
                    font_size: 18.0,
                    color: Color::WHITE,
                    ..default()
                },
            ));
        });
}

pub fn apply_generated_layout(
    commands: &mut Commands,
    reactions: &mut Reactions,
    game: &mut GameState,
    bowl_map: &mut BowlMap,
    layout: &GeneratedLayout,
) {
    reactions.plates_active = 0;
    reactions.plates_total = layout.plates.len() as u32;
    game.last_seed = layout.seed;
    game.last_goal_count = layout.goal_stones.len() as u32;
    game.last_blocker_count = layout.blocker_stones.len() as u32;
    game.last_plate_count = layout.plates.len() as u32;
    game.last_min_pushes = layout.solve_pushes.unwrap_or(0) as u32;
    game.last_per_stone_min = layout.per_stone_min_pushes as u32;
    game.victory_pos = layout.victory_pos;

    // Build the runtime bowl lookup from the layout.
    bowl_map.cells.clear();
    for (id, bowl) in layout.bowls.iter().enumerate() {
        for &cell in bowl {
            bowl_map.cells.insert(cell, id as u32);
        }
    }

    // Border walls.
    for gx in (GRID_X_MIN - 1)..=(GRID_X_MAX + 1) {
        spawn_wall(commands, gx, GRID_Y_MAX + 1);
        spawn_wall(commands, gx, GRID_Y_MIN - 1);
    }
    for gy in GRID_Y_MIN..=GRID_Y_MAX {
        spawn_wall(commands, GRID_X_MIN - 1, gy);
        spawn_wall(commands, GRID_X_MAX + 1, gy);
    }

    // Bowl cells underlay the floor — spawn before plates so plates render
    // on top.
    for (id, bowl) in layout.bowls.iter().enumerate() {
        for &(gx, gy) in bowl {
            spawn_bowl_cell(commands, gx, gy, id as u32);
        }
    }

    for &(gx, gy) in &layout.walls {
        spawn_wall(commands, gx, gy);
    }
    for &(gx, gy) in &layout.plates {
        spawn_plate(commands, gx, gy);
    }
    for &(gx, gy) in &layout.blocker_stones {
        spawn_blocker_stone(commands, gx, gy);
    }
    for &(gx, gy) in &layout.goal_stones {
        spawn_goal_stone(commands, gx, gy);
    }
    if let Some((gx, gy)) = layout.main_goal {
        spawn_main_goal(commands, gx, gy);
    }
    if let Some((gx, gy)) = layout.main_block {
        spawn_main_block(commands, gx, gy);
    }
    spawn_player(commands, layout.player.0, layout.player.1);
}

pub fn grid(gx: i32, gy: i32) -> Vec3 {
    Vec3::new(gx as f32 * TILE, gy as f32 * TILE, 0.0)
}

pub fn spawn_wall(commands: &mut Commands, gx: i32, gy: i32) {
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                // Lighter than before so the room geometry actually reads
                // against the dark floor background.
                color: Color::rgb(0.32, 0.32, 0.38),
                custom_size: Some(Vec2::splat(TILE)),
                ..default()
            },
            transform: Transform::from_translation(grid(gx, gy)),
            ..default()
        },
        Wall,
        PuzzleEntity,
    ));
}

pub fn spawn_player(commands: &mut Commands, gx: i32, gy: i32) {
    let pos = grid(gx, gy);
    let mut t = Transform::from_translation(pos);
    t.translation.z = 1.0;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.35, 0.65, 1.0),
                custom_size: Some(Vec2::splat(PLAYER_HALF * 2.0)),
                ..default()
            },
            transform: t,
            ..default()
        },
        Player,
        GridTarget(pos.truncate()),
        PuzzleEntity,
    ));
}

/// The stones that have to land on plates to win. Bright cyan so they read
/// as "the special ones" against the brown plates.
pub fn spawn_goal_stone(commands: &mut Commands, gx: i32, gy: i32) {
    let pos = grid(gx, gy);
    let mut t = Transform::from_translation(pos);
    t.translation.z = 0.5;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.35, 0.78, 0.90),
                custom_size: Some(Vec2::splat(BLOCK_HALF * 2.0)),
                ..default()
            },
            transform: t,
            ..default()
        },
        Stone,
        GoalStone,
        Pushable,
        GridTarget(pos.truncate()),
        PuzzleEntity,
    ));
}

/// Blocker stones: pushable obstacles. Plates ignore them — they exist to
/// be in the way. Darker, mundane-looking rock so the player reads them as
/// "not the win condition."
pub fn spawn_blocker_stone(commands: &mut Commands, gx: i32, gy: i32) {
    let pos = grid(gx, gy);
    let mut t = Transform::from_translation(pos);
    t.translation.z = 0.5;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.40, 0.36, 0.32),
                custom_size: Some(Vec2::splat(BLOCK_HALF * 2.0)),
                ..default()
            },
            transform: t,
            ..default()
        },
        Stone,
        Pushable,
        GridTarget(pos.truncate()),
        PuzzleEntity,
    ));
}

/// The single main block the player delivers to the MainGoal tile to win.
/// Pushed like any stone; gold so it reads as "the important one."
pub fn spawn_main_block(commands: &mut Commands, gx: i32, gy: i32) {
    let pos = grid(gx, gy);
    let mut t = Transform::from_translation(pos);
    t.translation.z = 0.6;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.95, 0.75, 0.20),
                custom_size: Some(Vec2::splat(BLOCK_HALF * 2.0)),
                ..default()
            },
            transform: t,
            ..default()
        },
        Stone,
        Pushable,
        MainBlock,
        GridTarget(pos.truncate()),
        PuzzleEntity,
    ));
}

/// The target tile for the main block. Magenta so it reads as a goal socket
/// distinct from the burnt-orange pressure plates.
pub fn spawn_main_goal(commands: &mut Commands, gx: i32, gy: i32) {
    let mut t = Transform::from_translation(grid(gx, gy));
    t.translation.z = -0.1;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.80, 0.30, 0.80),
                custom_size: Some(Vec2::splat(TILE * 0.95)),
                ..default()
            },
            transform: t,
            ..default()
        },
        MainGoal,
        PuzzleEntity,
    ));
}

pub fn spawn_bowl_cell(commands: &mut Commands, gx: i32, gy: i32, bowl_id: u32) {
    let mut t = Transform::from_translation(grid(gx, gy));
    // Below plates so plates render over bowl floor when stacked.
    t.translation.z = -0.2;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                color: Color::rgb(0.05, 0.08, 0.18),
                custom_size: Some(Vec2::splat(TILE)),
                ..default()
            },
            transform: t,
            ..default()
        },
        Bowl(bowl_id),
        PuzzleEntity,
    ));
}

pub fn spawn_plate(commands: &mut Commands, gx: i32, gy: i32) {
    let mut t = Transform::from_translation(grid(gx, gy));
    t.translation.z = -0.1;
    commands.spawn((
        SpriteBundle {
            sprite: Sprite {
                // Burnt orange so plates are obviously not the brown blocker
                // stones. Activates to green via update_pressure_plates.
                color: Color::rgb(0.85, 0.50, 0.18),
                custom_size: Some(Vec2::splat(TILE * 0.95)),
                ..default()
            },
            transform: t,
            ..default()
        },
        PressurePlate { activated: false },
        PuzzleEntity,
    ));
}

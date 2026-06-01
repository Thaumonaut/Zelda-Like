//! Dungeon Test — procedurally generated Sokoban PoC for the design doc.
//!
//! Module map:
//!   - config:     tunable constants (tile size, push timing, grid bounds…)
//!   - components: ECS components
//!   - resources:  ECS resources + events
//!   - rng:        small PCG32 (no deps)
//!   - generator:  reverse-Sokoban layout generation + seed mixing
//!   - spawn:      entity factories + the once-per-puzzle setup pipeline
//!   - player:     player movement and the charged-push pipeline
//!   - puzzle:     pressure-plate detection, victory pickup, reset
//!   - hud:        HUD text update systems

mod components;
mod config;
mod gates;
mod generator;
mod hud;
mod player;
mod puzzle;
mod resources;
mod rng;
mod solver;
mod spawn;

use bevy::prelude::*;

use crate::resources::{
    BowlMap, CurrentPuzzle, GameState, PendingGeneration, PushState, Reactions,
    ResetPuzzleEvent, RetryPuzzleEvent,
};
use crate::spawn::setup;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Dungeon Test".into(),
                        canvas: Some("#bevy".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: false,
                        resolution: (1024.0, 720.0).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(Color::rgb(0.10, 0.10, 0.14)))
        .init_resource::<Reactions>()
        .init_resource::<GameState>()
        .init_resource::<PushState>()
        .init_resource::<BowlMap>()
        .init_resource::<PendingGeneration>()
        .init_resource::<CurrentPuzzle>()
        .add_event::<ResetPuzzleEvent>()
        .add_event::<RetryPuzzleEvent>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                player::player_movement,
                player::process_push_charge.after(player::player_movement),
                player::animate_blocks.after(player::process_push_charge),
                puzzle::check_main_goal.after(player::animate_blocks),
                puzzle::update_pressure_plates.after(player::animate_blocks),
                puzzle::spawn_victory_item.after(puzzle::update_pressure_plates),
                puzzle::pickup_victory_item.after(puzzle::spawn_victory_item),
                puzzle::request_reset,
                puzzle::button_interaction.after(puzzle::request_reset),
                puzzle::reset_current_puzzle.after(puzzle::button_interaction),
                puzzle::apply_reset_start.after(puzzle::button_interaction),
                puzzle::apply_reset_finish.after(puzzle::apply_reset_start),
                hud::show_status.after(puzzle::apply_reset_finish),
                hud::show_victory,
            ),
        )
        .run();
}

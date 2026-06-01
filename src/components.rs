//! Marker and data components shared across systems.

use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Pushable;

/// Heavy block — generic pushable rock. Both goal stones and blockers carry
/// this marker; it's what other systems use for "is a heavy pushable."
#[derive(Component)]
pub struct Stone;

/// A *goal* stone — one that must land on a plate to win. Plates only
/// activate when a GoalStone is on top. Blocker stones don't carry this
/// marker, so pushing one onto a plate does nothing (it just sits there in
/// the way).
#[derive(Component)]
pub struct GoalStone;

/// The single "main" block a room is built around. Pushed like any stone, but
/// delivering it to the `MainGoal` tile is the win condition. Does not satisfy
/// pressure plates.
#[derive(Component)]
pub struct MainBlock;

/// The target tile for the `MainBlock`. Win fires when the block rests on it.
#[derive(Component)]
pub struct MainGoal;

#[derive(Component)]
pub struct Wall;

/// One cell of a bowl. Bowls are sunken regions of the floor — blocks can be
/// pushed within a bowl but not across its boundary in either direction. The
/// inner `u32` is the bowl's id (cells of the same bowl share an id). The id is
/// dormant while bowls are disabled; kept for when they return as a gate type.
#[derive(Component)]
#[allow(dead_code)]
pub struct Bowl(pub u32);

#[derive(Component)]
pub struct VictoryItem;

#[derive(Component)]
pub struct StatusText;

#[derive(Component)]
pub struct VictoryText;

/// "Reset" UI button — restarts the current puzzle from its initial state
/// without regenerating.
#[derive(Component)]
pub struct ResetButton;

/// "Next" UI button — generates a new puzzle (same as pressing R).
#[derive(Component)]
pub struct NextButton;

/// Marker on every entity produced by `apply_generated_layout` so a reset can
/// despawn the puzzle and leave the camera / HUD intact.
#[derive(Component)]
pub struct PuzzleEntity;

#[derive(Component)]
pub struct PressurePlate {
    pub activated: bool,
}

/// Grid-aligned destination for a Pushable. Pushes update this discretely by
/// one tile; the block's translation eases toward it each frame.
#[derive(Component)]
pub struct GridTarget(pub Vec2);

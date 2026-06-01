//! HUD text update systems. The HUD entities are spawned by `spawn::spawn_hud`.

use bevy::prelude::*;

use crate::components::{StatusText, VictoryText};
use crate::resources::{GameState, PendingGeneration, Reactions};

pub fn show_status(
    reactions: Res<Reactions>,
    game: Res<GameState>,
    pending: Res<PendingGeneration>,
    mut text_q: Query<&mut Text, With<StatusText>>,
) {
    if !reactions.is_changed() && !game.is_changed() && !pending.is_changed() {
        return;
    }
    let Ok(mut text) = text_q.get_single_mut() else {
        return;
    };

    if pending.seed.is_some() {
        text.sections[0].value = "Generating puzzle…".to_string();
        return;
    }

    if game.generation_failed {
        text.sections[0].value =
            "Generation failed — the chosen gate template didn't yield a solvable layout.\n\
             Press Next or R to try another."
                .to_string();
        return;
    }

    let total = if game.last_min_pushes == 0 {
        "?".to_string()
    } else {
        format!("{}p", game.last_min_pushes)
    };
    text.sections[0].value = format!(
        "WASD/Arrows — push the bright blocks onto the matching goal tiles; brown blocks are obstacles. R for new.\n\
         Puzzle #{}  seed {:08x}   Blockers {}   Solver {} total / {}p main",
        game.reset_count,
        game.last_seed,
        game.last_blocker_count,
        total,
        game.last_per_stone_min,
    );
}

pub fn show_victory(
    game: Res<GameState>,
    mut text_q: Query<&mut Text, With<VictoryText>>,
) {
    if !game.is_changed() {
        return;
    }
    let Ok(mut text) = text_q.get_single_mut() else {
        return;
    };
    text.sections[0].value = if game.won {
        "VICTORY!\nPress R for a new puzzle.".to_string()
    } else {
        String::new()
    };
}

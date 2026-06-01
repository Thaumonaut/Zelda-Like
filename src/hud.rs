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
        text.sections[0].value =
            "Generating puzzle…\nLooking for a hard one — this can take a moment.".to_string();
        return;
    }

    if game.generation_failed {
        text.sections[0].value =
            "Generation failed — couldn't find a puzzle meeting the 20-push-per-stone floor.\n\
             Press Next or R to try a new seed."
                .to_string();
        return;
    }

    let total = if game.last_min_pushes == 0 {
        "?".to_string()
    } else {
        format!("{}p", game.last_min_pushes)
    };
    text.sections[0].value = format!(
        "WASD/Arrows — push the BLUE stones onto plates. Brown stones are blockers. R for new.\n\
         Puzzle #{}  seed {:08x}   Goals {}  Blockers {}   Min {}p/stone  Total {}   Held {}/{}",
        game.reset_count,
        game.last_seed,
        game.last_goal_count,
        game.last_blocker_count,
        game.last_per_stone_min,
        total,
        reactions.plates_active,
        reactions.plates_total,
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

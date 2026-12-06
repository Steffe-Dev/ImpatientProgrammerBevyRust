use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// if let Some(p1_ready) = gamepads.iter().next() {
//     if let Some(left_stick_x) = p1_ready.get(GamepadAxis::LeftStickX) {
//         if left_stick_x.abs() > GAMEPAD_JITTER {
//             direction.x += left_stick_x;
//         }
//     }
//     if let Some(left_stick_y) = p1_ready.get(GamepadAxis::LeftStickY) {
//         if left_stick_y.abs() > GAMEPAD_JITTER {
//             direction.y += left_stick_y;
//         }
//     }
// }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AnimationType {
    Walk,
    Run,
    Jump,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationDefinition {
    pub start_row: usize,
    pub frame_count: usize,
    pub frame_time: f32,
    pub directional: bool,
}

#[derive(Component, Asset, TypePath, Debug, Clone, Serialize, Deserialize)]
pub struct CharacterEntry {
    pub name: String,
    pub max_health: f32,
    pub base_move_speed: f32,
    pub run_speed_multiplier: f32,
    pub texture_path: String,
    pub tile_size: String,
    pub atlas_columns: usize,
    pub animations: HashMap<AnimationType, AnimationDefinition>,
}

impl CharacterEntry {
    pub fn calculate_max_animation_row(&self) -> usize {
        self.animations
            .values()
            .map(|def| {
                if def.directional {
                    def.start_row + 3
                } else {
                    def.start_row
                }
            })
            .max()
            .unwrap_or(0)
    }
}

#[derive(Asset, TypePath, Debug, Clone, Serialize, Deserialize)]
pub struct CharactersList {
    pub characters: Vec<CharacterEntry>,
}

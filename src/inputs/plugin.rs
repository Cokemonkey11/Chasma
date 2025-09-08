use bevy::prelude::*;

use super::camera_input::camera_controller;
use super::selection_input::{handle_selection_input, update_selection_box_ui, SelectionBoxState};
use super::unit_input::handle_unit_input;
use super::game_input::{pause_toggle_system, input_mapping_system};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app

            .init_resource::<SelectionBoxState>()
            .add_systems(Update, update_selection_box_ui)

            // General input mappings and gameplay toggles
            .add_systems(Update, input_mapping_system)
            .add_systems(Update, pause_toggle_system)

            // Camera + unit input systems
            .add_systems(Update, camera_controller)
            .add_systems(Update, handle_selection_input)
            .add_systems(Update, handle_unit_input);
    }
}

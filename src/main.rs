use bevy::prelude::*;
use bevy::window::{Window, WindowPlugin};
use bevy::render::{RenderPlugin, settings::WgpuSettings};

// --- Modules ---
mod setup;
mod actions;
mod state;
mod heightmap_data;
mod terrain;
mod units;
mod props;
mod inputs;
// mod ui; // Uncomment when UI is ready

// --- Re-exports ---
use actions::ActionState;
use state::GameState;
use inputs::camera_input::camera_controller;
use inputs::InputPlugin;
use terrain::TerrainPlugin;
use units::UnitPlugin;
use props::PropsStackPlugin;
// use ui::{spawn_pause_overlay, despawn_pause_overlay}; // Uncomment when UI is ready

fn main() {
    let mut wgpu_settings = WgpuSettings::default();
    wgpu_settings.limits.max_texture_dimension_2d = 16_384;

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(RenderPlugin {
                    render_creation: wgpu_settings.into(),
                    ..Default::default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Chasma".to_string(),
                        resolution: (1920., 1080.).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        // --- Core Resources ---
        .init_resource::<ActionState>()
        .init_state::<GameState>()

        // --- Domain Plugins ---
        .add_plugins(PropsStackPlugin)
        .add_plugins(TerrainPlugin)
        .add_plugins(UnitPlugin)
        .add_plugins(InputPlugin)

        // --- Game Setup ---
        .add_systems(Startup, setup::setup)

        // --- Pause Menu UI ---
        // .add_systems(OnEnter(GameState::Paused), spawn_pause_overlay)
        // .add_systems(OnExit(GameState::Paused), despawn_pause_overlay)

        // --- Runtime Systems ---
        .add_systems(Update, camera_controller.run_if(in_state(GameState::Running)))

        .run();
}

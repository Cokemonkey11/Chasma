use bevy::prelude::*;
use bevy::input::mouse::{MouseButtonInput, MouseWheel};
use bevy::render::camera::Camera;
use bevy::window::PrimaryWindow;

use crate::inputs::components::UnitSelected;
use crate::units::components::PlayerUnit;

pub fn select_units(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut query: Query<(&Transform, Entity), With<UnitSelected>>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let Ok((camera, camera_transform)) = camera_q.single() else { return; };
    let Ok(window) = windows.single() else { return; };

    let Some(cursor_pos) = window.cursor_position() else { return; };

    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_pos) else { return; };
    let ray_pos = ray.origin;

    let mut closest_entity: Option<Entity> = None;
    let mut closest_dist = f32::MAX;

    for (transform, entity) in query.iter() {
        let dist = ray_pos.distance(transform.translation);
        if dist < 1.0 && dist < closest_dist {
            closest_dist = dist;
            closest_entity = Some(entity);
        }
    }

    if let Some(entity) = closest_entity {
        info!("Selected entity: {:?}", entity);
        // Mark as selected or do whatever you need
    }
}
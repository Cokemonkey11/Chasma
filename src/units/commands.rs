use bevy::prelude::*;
use crate::units::components::{UnitSelected, OwnedByPlayer, PlayerUnit, UnitMovementTarget};

pub fn issue_unit_commands(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut selected: Query<&mut UnitSelected>,
    mut query: Query<(&mut Transform, &OwnedByPlayer), With<PlayerUnit>>,
) {
    if !mouse_buttons.just_pressed(MouseButton::Right) {
        return;
    }

    let Ok((camera, camera_transform)) = camera_q.single() else { return };
    let Ok(window) = windows.single() else { return };

    let Some(cursor_pos) = window.cursor_position() else { return };

    if let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_pos) {
        let ray_pos = ray.origin;

        for (mut transform, _) in query.iter_mut() {
            transform.translation.x = ray_pos.x;
            transform.translation.z = ray_pos.z;
        }
    }
}

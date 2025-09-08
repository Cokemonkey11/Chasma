use bevy::prelude::*;
use super::components::*;

pub fn update_unit_movement(
    mut q: Query<(&mut Transform, &UnitMovementTarget), With<UnitSelected>>,
    time: Res<Time>,
) {
    for (mut transform, target) in q.iter_mut() {
        let direction = target.target - transform.translation;
        let distance = direction.length();

        if distance > 0.1 {
            let move_step = direction.normalize() * time.delta_secs() * 5.0;
            transform.translation += move_step.min(direction);
        }
    }
}

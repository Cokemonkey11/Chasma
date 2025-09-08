use bevy::prelude::*;
use crate::units::components::{OwnedByPlayer, PlayerUnit, UnitSelected, Unit};

pub fn spawn_player_units(mut commands: Commands) {
    for i in 0..5 {
        commands.spawn((
            Unit,
            PlayerUnit,
            OwnedByPlayer,
            Transform::from_xyz(i as f32 * 3.0, 45.0, 0.0), // spread out and above height 40
            GlobalTransform::default(),
        ));
    }
}

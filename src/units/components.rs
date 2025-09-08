use bevy::prelude::*;

#[derive(Component)]
pub struct Unit;

#[derive(Component)]
pub struct PlayerUnit;

#[derive(Component)]
pub struct UnitSelected;

#[derive(Component)]
pub struct OwnedByPlayer;

#[derive(Component)]
pub struct UnitMovementTarget {
    pub target: Vec3,
}

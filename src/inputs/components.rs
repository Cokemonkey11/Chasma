use bevy::prelude::*;

use crate::heightmap_data::sample_height;

/// Tag for units the player controls
#[derive(Component)]
pub struct PlayerUnit;

/// Tag for currently selected units
#[derive(Component, Default)]
pub struct UnitSelected(pub bool);

/// Stores who owns the unit (will be expanded later)
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnitOwner {
    Player,
    Enemy,
}

/// Movement target for units
#[derive(Component, Default)]
pub struct MoveTarget(pub Option<Vec3>);

/// Marker for the main unit camera (if we need it later)
#[derive(Component)]
pub struct UnitCamera;


#[derive(Component)]
pub struct CameraOrbit {
    pub focus: Vec3,
    pub radius: f32,
    pub yaw: f32,
    pub pitch: f32,
}

#[derive(Component)]
pub struct SelectionBoxTag;
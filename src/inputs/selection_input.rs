use bevy::prelude::*;

use crate::inputs::components::*;
use crate::units::components::{PlayerUnit, UnitSelected};
use bevy::window::PrimaryWindow;

#[derive(Resource, Default, Debug)]
pub struct SelectionBoxState {
    pub dragging: bool,
    pub start: Vec2,
    pub current: Vec2,
    pub entity: Option<Entity>,
}

pub fn handle_selection_input(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut commands: Commands,
    units: Query<(Entity, &Transform), With<PlayerUnit>>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let Ok((camera, camera_transform)) = camera_q.single() else { return };
    let Ok(window) = windows.single() else { return };
    let Some(cursor_pos) = window.cursor_position() else { return };

    if let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_pos) {
        let ray_pos = ray.origin;

        let mut closest = None;
        let mut closest_dist = 5.0;

        for (entity, transform) in units.iter() {
            let dist = ray_pos.distance(transform.translation);

            if dist < closest_dist {
                closest = Some(entity);
                closest_dist = dist;
            }
        }

        for (entity, _) in units.iter() {
            commands.entity(entity).remove::<UnitSelected>();
        }

        if let Some(entity) = closest {
            commands.entity(entity).insert(UnitSelected);
        }
    }
}


pub fn update_selection_box_ui(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut state: ResMut<SelectionBoxState>,
    mut node_q: Query<(&mut Node, &mut Visibility), With<SelectionBoxTag>>,
) {
    let Ok(window) = windows.single() else { return };

    if buttons.just_pressed(MouseButton::Left) {
        if let Some(pos) = window.cursor_position() {
            state.dragging = true;
            state.start = pos;
            state.current = pos;

            if state.entity.is_none() {
                let e = commands.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(pos.x),
                        top: Val::Px(pos.y),
                        width: Val::Px(0.0),
                        height: Val::Px(0.0),
                        border: UiRect::all(Val::Px(1.0)), // Thin border
                        ..default()
                    },
                    BorderColor(Color::linear_rgb(0.0, 0.8, 0.0)),
                    Visibility::Visible, // Initially visible
                    SelectionBoxTag,
                )).id();

                state.entity = Some(e);
            } else if let Some(e) = state.entity {
                if let Ok((mut node, mut vis)) = node_q.get_mut(e) {
                    node.left = Val::Px(pos.x);
                    node.top = Val::Px(pos.y);
                    node.width = Val::Px(0.0);
                    node.height = Val::Px(0.0);
                    *vis = Visibility::Visible;
                }
            }
        }
    }

    if buttons.pressed(MouseButton::Left) && state.dragging {
        if let Some(pos) = window.cursor_position() {
            state.current = pos;

            let min = state.start.min(pos);
            let max = state.start.max(pos);

            if let Some(e) = state.entity {
                if let Ok((mut node, _)) = node_q.get_mut(e) {
                    node.left = Val::Px(min.x);
                    node.top = Val::Px(min.y);
                    node.width = Val::Px(max.x - min.x);
                    node.height = Val::Px(max.y - min.y);
                }
            }
        }
    }

    if buttons.just_released(MouseButton::Left) {
        state.dragging = false;

        if let Some(e) = state.entity {
            if let Ok((mut node, mut vis)) = node_q.get_mut(e) {
                // Hiding the node is cleaner than shrinking it
                *vis = Visibility::Hidden;
                node.width = Val::Px(0.0);
                node.height = Val::Px(0.0);
            }
        }
    }
}

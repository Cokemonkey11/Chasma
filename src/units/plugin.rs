use bevy::prelude::*;
use crate::units::commands::issue_unit_commands;
use crate::units::components::*;
use crate::units::selection::select_units;
use crate::units::spawning::spawn_player_units;

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub enum UnitSystemSet {
    Spawn,
    Select,
    Command,
}

pub struct UnitPlugin;

impl Plugin for UnitPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(Update, (
            UnitSystemSet::Spawn,
            UnitSystemSet::Select.after(UnitSystemSet::Spawn),
            UnitSystemSet::Command.after(UnitSystemSet::Select),
        ).chain())
        .add_systems(Update, (
            spawn_player_units.in_set(UnitSystemSet::Spawn),
            select_units.in_set(UnitSystemSet::Select),
            issue_unit_commands.in_set(UnitSystemSet::Command),
        ));
    }
}

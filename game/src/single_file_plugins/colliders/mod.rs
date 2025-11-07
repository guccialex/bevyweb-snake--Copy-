use crate::*;
use bevy::prelude::*;

mod appearance;
mod collider;
mod trigger_message_on_contact_event;

pub use collider::Collider;

use appearance::add_collider_visualization_system;
use trigger_message_on_contact_event::player_contact_system;
pub use trigger_message_on_contact_event::TriggerMessageOnContactEvent;

/// Plugin that provides contact detection and trigger functionality.
pub fn colliders_plugin(app: &mut App) {
    app.add_systems(
        Update,
        (add_collider_visualization_system, player_contact_system),
    );
}



#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ContactEventType {
    Enter,
    Exit,
    Stay,
}

#[derive(Debug)]
pub enum ContactEventFilter {
    Player,
    Any,
}



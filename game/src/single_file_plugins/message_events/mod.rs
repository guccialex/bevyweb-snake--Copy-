use crate::*;
use bevy::prelude::*;


mod add_components;
mod world_event;
mod remove_components;
mod despawn_entities;

pub use add_components::AddComponents;
pub use world_event::WorldEvent;
pub use remove_components::RemoveComponents;
pub use despawn_entities::DespawnEntities;

/// Plugin that provides contact detection and trigger functionality.
pub fn message_events_plugin(app: &mut App) {
    app
    
    ;
    
    // .add_systems(
    //     Update,
    //     (),
    // );
}



//messages are also contact events
//messages dont HAVE to be on their own entities right? because im kind of setting them up to be that way
//then each message is separate? no. each message is held in worldmessage, and that 

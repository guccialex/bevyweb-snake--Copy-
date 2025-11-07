
use crate::*;
use bevy::prelude::*;





#[derive(Component, Clone)]
pub enum WorldEvent{
    AddComponents(AddComponents),
    RemoveComponents(RemoveComponents),
    DespawnEntities(DespawnEntities),
    RespawnMessage(RespawnMessage),
    EditSnakeLength(EditSnakeLength),
    UpdateEntityTextDisplay(UpdateEntityTextDisplay),
    RespawnFruit(RespawnFruit),
    UpdateKeyRepeatRate(UpdateKeyRepeatRate),
    UpdateCheckpointMessage(UpdateCheckpointMessage),
    Demon(Demon),
    DialogueComponentTextDisplayUpdated(DialogueComponentTextDisplayUpdated),
    Multiple(Vec<WorldEvent>),
}

/// Macro to simplify the match statement by generating all the repetitive match arms.
/// This makes adding new variants much easier - just add them to the appropriate category!
macro_rules! impl_send_to_world {
    (
        messages: [$($msg_variant:ident),* $(,)?],
        events: [$($evt_variant:ident),* $(,)?],
        custom: [$($custom_variant:ident),* $(,)?],
    ) => {
        impl WorldEvent {
            pub fn send_to_world(&self, world: &mut World) {
                match self {
                    // Message types - use world.write_message()
                    $(WorldEvent::$msg_variant(x) => { world.write_message(x.clone()); })*
                    
                    // Event types - use world.trigger()
                    $(WorldEvent::$evt_variant(x) => { world.trigger(x.clone()); })*
                    
                    // Custom handlers with their own send_to_world methods
                    $(WorldEvent::$custom_variant(x) => { x.send_to_world(world); })*
                    
                    // Recursive handling for multiple events
                    WorldEvent::Multiple(events) => {
                        for event in events {
                            event.send_to_world(world);
                        }
                    },
                }
            }
        }
    };
}

// Use the macro to generate the implementation
impl_send_to_world! {
    messages: [
        RespawnMessage,
        EditSnakeLength,
        UpdateEntityTextDisplay,
        RespawnFruit,
    ],
    events: [
        UpdateKeyRepeatRate,
        UpdateCheckpointMessage,
        Demon,
        DialogueComponentTextDisplayUpdated,
    ],
    custom: [
        AddComponents,
        RemoveComponents,
        DespawnEntities,
    ],
}

//an enum holding the thing with the same name as it is annoying. can i get around that? or i just have to deal with it. otherwise
//how could i do something like, get rid of events with... well. i would do it by filtering for those components and removeing those
//using like the bevy system to find and remove, ecs compliant




// // Implement WorldMessage for common message types
// impl_world_message!(RespawnMessage, EditSnakeLength, UpdateEntityTextDisplay, RespawnFruit);

// // Implement WorldMessage for types that use world.trigger()
// impl_world_message_trigger!(UpdateKeyRepeatRate, UpdateCheckpointMessage, Demon, DialogueComponentTextDisplayUpdated);


// /// A trait for types that can send themselves as messages to the world.
// pub trait WorldMessage: Send + Sync + 'static {
//     fn send_to_world(
//         &self,
//         world: &mut World,
//         event_type: &ContactEventType,
//         entity_interacting_with_collider: Entity,
//     );
//     fn clone_box(&self) -> Box<dyn WorldMessage>;
// }

// /// A collection of messages that can be sent together.
// pub struct MessageGroup(Vec<Box<dyn WorldMessage>>);

// impl MessageGroup {
//     /// Creates an empty message group.
//     pub fn new() -> Self {
//         Self(Vec::new())
//     }

//     /// Creates a message group from a single message.
//     pub fn from_message<M: WorldMessage + 'static>(message: M) -> Self {
//         Self(vec![Box::new(message)])
//     }

//     /// Adds a message to this group.
//     pub fn add<M: WorldMessage + 'static>(&mut self, message: M) {
//         self.0.push(Box::new(message));
//     }

//     /// Adds a message to this group (builder pattern).
//     pub fn with<M: WorldMessage + 'static>(mut self, message: M) -> Self {
//         self.add(message);
//         self
//     }

//     /// Sends all messages in this group to the world.
//     pub fn send_all(&self, world: &mut World, event_type: &ContactEventType, entity: Entity) {
//         for msg in &self.0 {
//             msg.send_to_world(world, event_type, entity);
//         }
//     }

//     /// Checks if this group is empty.
//     pub fn is_empty(&self) -> bool {
//         self.0.is_empty()
//     }

//     /// Returns the number of messages in this group.
//     pub fn len(&self) -> usize {
//         self.0.len()
//     }
// }

// impl Default for MessageGroup {
//     fn default() -> Self {
//         Self::new()
//     }
// }

// impl Clone for MessageGroup {
//     fn clone(&self) -> Self {
//         Self(self.0.iter().map(|msg| msg.clone_box()).collect())
//     }
// }


// impl Clone for Box<dyn WorldMessage> {
//     fn clone(&self) -> Self {
//         self.clone_box()
//     }
// }

// /// Macro to implement WorldMessage for types that implement Message or can be used with trigger().
// #[macro_export]
// macro_rules! impl_world_message {
//     ($($type:ty),* $(,)?) => {
//         $(
//             impl WorldMessage for $type {
//                 fn send_to_world(&self, world: &mut World, event_type: &ContactEventType, _entity_interacting_with_collider: Entity)
//                 where
//                     Self: Clone + Message,
//                 {
//                     world.write_message(self.clone());
//                 }

//                 fn clone_box(&self) -> Box<dyn WorldMessage> {
//                     Box::new(self.clone())
//                 }
//             }
//         )*
//     };
// }

// /// Macro to implement WorldMessage for types that use world.trigger()
// #[macro_export]
// macro_rules! impl_world_message_trigger {
//     ($($type:ty),* $(,)?) => {
//         $(
//             impl WorldMessage for $type {
//                 fn send_to_world(&self, world: &mut World, _event_type: &ContactEventType, _entity_interacting_with_collider: Entity) {
//                     world.trigger(self.clone());
//                 }

//                 fn clone_box(&self) -> Box<dyn WorldMessage> {
//                     Box::new(self.clone())
//                 }
//             }
//         )*
//     };
// }

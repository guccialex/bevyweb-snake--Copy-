use crate::*;
use bevy::prelude::*;

use super::collider::Collider;
use super::ContactEventFilter;
use super::ContactEventType;



//when a contact event occurs on the parent that satisfies these conditions, send the contact events associated with this
#[derive(Debug, Component)]
pub struct TriggerMessageOnContactEvent{
    event_type: ContactEventType,
    filter: ContactEventFilter,
    entities_currently_inside: Vec<Entity>,
}

impl TriggerMessageOnContactEvent {
    pub fn new(
        event_type: ContactEventType,
        filter: ContactEventFilter,
    ) -> Self {
        Self {
            event_type,
            filter,
            entities_currently_inside: Vec::new(),
        }
    }
}


// check for contact events, and if they pass the filter, they get sent
pub fn player_contact_system(world: &mut World) {
    // Store world events to send after we're done with queries
    let mut events_to_send: Vec<WorldEvent> = Vec::new();

    {
        let mut system_state: SystemState<(
            // Trigger entities with their parent reference and world event
            Query<(Entity, &ChildOf, &mut TriggerMessageOnContactEvent, &WorldEvent)>,
            // Player entities (exclude colliders - colliders don't trigger colliders)
            Query<(Entity, &Transform), (With<PlayerControlled>, Without<Collider>)>,
            // Non-player entities (exclude colliders)
            Query<(Entity, &Transform), (Without<PlayerControlled>, Without<Collider>)>,
            // Parent colliders
            Query<(&Transform, &Collider)>,
        )> = SystemState::new(world);

        let (mut trigger_query, player_query, entity_query, collider_query) =
            system_state.get_mut(world);

        // Process each trigger entity
        for (_trigger_entity, child_of, mut trigger_component, world_event) in trigger_query.iter_mut()
        {
            // Get the parent's collider and transform
            let Ok((parent_transform, collider)) = collider_query.get(child_of.0) else {
                // Parent doesn't have a collider, skip this trigger
                continue;
            };

            // Determine which entities to check based on the filter
            let entities_to_check: Vec<(Entity, &Transform)> = match trigger_component.filter {
                ContactEventFilter::Player => {
                    // Only check player entities
                    player_query.iter().collect()
                }
                ContactEventFilter::Any => {
                    // Check all non-collider entities (both players and non-players)
                    player_query
                        .iter()
                        .chain(entity_query.iter())
                        .collect()
                }
            };

            // Check which entities are currently inside the collider
            let mut currently_inside: Vec<Entity> = Vec::new();
            for (entity, transform) in entities_to_check {
                if collider.contains_transform(parent_transform, transform) {
                    currently_inside.push(entity);
                }
            }

            // Determine which entities entered, exited, or stayed
            let previously_inside = &trigger_component.entities_currently_inside;
            
            let entered: Vec<Entity> = currently_inside
                .iter()
                .filter(|e| !previously_inside.contains(e))
                .copied()
                .collect();
            
            let exited: Vec<Entity> = previously_inside
                .iter()
                .filter(|e| !currently_inside.contains(e))
                .copied()
                .collect();
            
            let staying: Vec<Entity> = currently_inside
                .iter()
                .filter(|e| previously_inside.contains(e))
                .copied()
                .collect();

            // Send events based on the trigger's event type
            match trigger_component.event_type {
                ContactEventType::Enter => {
                    if !entered.is_empty() {
                        events_to_send.push(world_event.clone());
                    }
                }
                ContactEventType::Exit => {
                    if !exited.is_empty() {
                        events_to_send.push(world_event.clone());
                    }
                }
                ContactEventType::Stay => {
                    if !staying.is_empty() {
                        events_to_send.push(world_event.clone());
                    }
                }
            }

            // Update the stored entities
            trigger_component.entities_currently_inside = currently_inside;
        }

        system_state.apply(world);
    }

    // Send all queued events
    for event in events_to_send {
        event.send_to_world(world);
    }
}
// pub fn player_contact_system(world: &mut World) {
//     struct MessageToSend {
//         message: Box<dyn WorldMessage>,
//         event_type: ContactEventType,
//         entity: Entity,
//     }

//     let mut messages_to_send: Vec<MessageToSend> = Vec::new();

//     {
//         let mut system_state: SystemState<(
//             Query<(Entity, &Transform), (With<PlayerControlled>, Without<TriggerOnEntityContact>)>,
//             Query<
//                 (Entity, &Transform),
//                 (Without<PlayerControlled>, Without<TriggerOnEntityContact>),
//             >,
//             Query<(Entity, &Transform, &Collider, &mut TriggerOnEntityContact)>,
//         )> = SystemState::new(world);

//         let (player_query, entity_query, mut trigger_query) = system_state.get_mut(world);

//         for (trigger_entity, transform, collider, mut trigger_component) in trigger_query.iter_mut()
//         {
//             let mut currently_inside = Vec::new();

//             // Check what entities are currently inside the collider
//             // We need to iterate through each trigger to determine which entities to check
//             let mut entities_to_check_set = std::collections::HashSet::new();

//             // Collect all entities that any trigger cares about
//             for trigger in trigger_component.contact_triggers.iter() {
//                 match trigger.contact_event_filter {
//                     ContactEventFilter::Player => {
//                         if let Ok((entity, _)) = player_query.single() {
//                             entities_to_check_set.insert(entity);
//                         }
//                     }
//                     ContactEventFilter::Any => {
//                         for (entity, _) in entity_query.iter() {
//                             entities_to_check_set.insert(entity);
//                         }
//                     }
//                 }
//             }

//             // Check which entities are actually inside
//             for entity in entities_to_check_set.iter() {
//                 let entity_transform = if let Ok((_, t)) = player_query.get(*entity) {
//                     t
//                 } else if let Ok((_, t)) = entity_query.get(*entity) {
//                     t
//                 } else {
//                     continue;
//                 };

//                 if collider.contains_transform(transform, entity_transform) {
//                     currently_inside.push(*entity);
//                 }
//             }

//             // Now check each trigger individually
//             for trigger in trigger_component.contact_triggers.iter() {
//                 // Filter entities based on this trigger's filter
//                 let entities_for_this_trigger: Vec<Entity> = match trigger.contact_event_filter {
//                     ContactEventFilter::Player => {
//                         if let Ok((player_entity, _)) = player_query.single() {
//                             vec![player_entity]
//                         } else {
//                             vec![]
//                         }
//                     }
//                     ContactEventFilter::Any => entity_query.iter().map(|(e, _)| e).collect(),
//                 };

//                 for entity in entities_for_this_trigger {
//                     let is_inside = currently_inside.contains(&entity);
//                     let was_inside = trigger_component
//                         .entities_currently_inside
//                         .contains(&entity);

//                     match trigger.contact_event_type {
//                         ContactEventType::Enter => {
//                             if is_inside && !was_inside {
//                                 messages_to_send.push(MessageToSend {
//                                     message: trigger.message_to_send.clone_box(),
//                                     event_type: ContactEventType::Enter,
//                                     entity,
//                                 });
//                             }
//                         }
//                         ContactEventType::Exit => {
//                             if !is_inside && was_inside {
//                                 messages_to_send.push(MessageToSend {
//                                     message: trigger.message_to_send.clone_box(),
//                                     event_type: ContactEventType::Exit,
//                                     entity,
//                                 });
//                             }
//                         }
//                         ContactEventType::Stay => {
//                             if is_inside {
//                                 messages_to_send.push(MessageToSend {
//                                     message: trigger.message_to_send.clone_box(),
//                                     event_type: ContactEventType::Stay,
//                                     entity,
//                                 });
//                             }
//                         }
//                     }
//                 }
//             }

//             // Update the entities_currently_inside for this trigger component
//             trigger_component.entities_currently_inside = currently_inside;
//         }

//         system_state.apply(world);
//         world.flush();
//     }

//     // Send all queued messages
//     for message in messages_to_send {
//         message
//             .message
//             .send_to_world(world, &message.event_type, message.entity);
//     }
// }









//or are contact triggers kids?
//the collider maintains whats inside it, and then the entity has children, or just has relationships to it
//where it's 
//otherwise how can you remove contact trigger if they're just in a list
//how would it even fix the issue if i had them as children? if the way the children worked was,
//the messages as components attached
//turn the
//because right now, i dont know how to get rid of contact events in a specific way
//unless something specific holds them
//or they're tagged? normally the tag is the name of teh component itself, but im removing that adn turning
//them into a list of the impls
//so how do i even do this?
//children with -Message Component- and then it also has "TriggerMessageComponentsOnEnter"
//each child
//so the collider entity has a list of children, and, sends a message to each of its children "trigger"
//collider entity has the related entitties
//maybe create the children and the parent has no reference to them, the children just have reference to the parent
//and when something enters the collider
//enum of all the messages, they all implement
//you have a list of world messages, which is an enum
//collider trigger
/*
it's TriggerWithCollider( Vec<TriggerType, TriggerFilter, Message> )

maybe optional id? how would i get things to have reference to a trigger. if the trigger was an entity, it'd
be simple to have other things to get references to them/delete them
it also would be simple to add new ones

how would collisions register? go through all the parents, check collisions, if colliding, go through all the children

how to do it ecs style? separate entities, trigger type, filter, message are components

*/

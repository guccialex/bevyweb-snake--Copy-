use super::{ WorldEvent};
use bevy::prelude::*;

/// Trait for types that can insert a specific component instance into an entity.
pub trait ComponentInserter: Send + Sync {
    /// Insert the component into the given entity.
    /// Takes ownership of self (boxed) to move the component data.
    fn insert(self: Box<Self>, entity: &mut EntityWorldMut);
    /// Clone this inserter into a boxed trait object.
    fn clone_box(&self) -> Box<dyn ComponentInserter>;
}

/// Generic implementation that stores an actual component instance.
struct TypedInserter<T: Component + Clone> {
    component: T,
}

impl<T: Component + Clone> ComponentInserter for TypedInserter<T> {
    fn insert(self: Box<Self>, entity: &mut EntityWorldMut) {
        entity.insert(self.component);
    }

    fn clone_box(&self) -> Box<dyn ComponentInserter> {
        Box::new(TypedInserter {
            component: self.component.clone(),
        })
    }
}

/// Clone implementation for boxed trait objects.
impl Clone for Box<dyn ComponentInserter> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}


#[derive(Clone)]
pub struct AddComponents {
    pub entity: Entity,
    inserters: Vec<Box<dyn ComponentInserter>>,
}

impl AddComponents {
    /// Creates a new AddComponents message for the given entity.
    pub fn new(entity: Entity) -> Self {
        Self {
            entity,
            inserters: Vec::new(),
        }
    }

    /// Adds a component instance to be inserted (builder pattern).
    pub fn with<T: Component + Clone>(mut self, component: T) -> Self {
        self.inserters.push(Box::new(TypedInserter { component }));
        self
    }

    /// Convenience method to create a message that adds a single component.
    pub fn single<T: Component + Clone>(entity: Entity, component: T) -> Self {
        Self::new(entity).with(component)
    }

    /// Send this message to the world by inserting all components into the target entity.
    pub fn send_to_world(&self, world: &mut World) {
        if let Ok(mut entity_mut) = world.get_entity_mut(self.entity) {
            // Clone the inserters vec so we can consume them
            let inserters: Vec<Box<dyn ComponentInserter>> =
                self.inserters.iter().map(|i| i.clone_box()).collect();
            for inserter in inserters {
                inserter.insert(&mut entity_mut);
            }
        }
    }
}

// impl WorldEvent for AddComponents {
//     fn send_to_world(
//         &self,
//         world: &mut World,
//         _event_type: &ContactEventType,
//         _entity_interacting_with_collider: Entity,
//     ) {
//         if let Ok(mut entity_mut) = world.get_entity_mut(self.entity) {
//             // Clone the inserters vec so we can consume them
//             let inserters: Vec<Box<dyn ComponentInserter>> =
//                 self.inserters.iter().map(|i| i.clone_box()).collect();
//             for inserter in inserters {
//                 inserter.insert(&mut entity_mut);
//             }
//         }
//     }

//     fn clone_box(&self) -> Box<dyn WorldMessage> {
//         Box::new(self.clone())
//     }
// }

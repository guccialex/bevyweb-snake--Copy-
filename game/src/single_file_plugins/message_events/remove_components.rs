
use bevy::prelude::*;


/// Trait for types that can remove a specific component type from an entity.
pub trait ComponentRemover: Send + Sync {
    /// Remove the component from the given entity.
    fn remove(&self, entity: &mut EntityWorldMut);
    /// Clone this remover into a boxed trait object.
    fn clone_box(&self) -> Box<dyn ComponentRemover>;
}

/// Generic implementation that stores type information via PhantomData.
struct TypedRemover<T: Component>(std::marker::PhantomData<T>);

impl<T: Component> ComponentRemover for TypedRemover<T> {
    fn remove(&self, entity: &mut EntityWorldMut) {
        entity.remove::<T>();
    }

    fn clone_box(&self) -> Box<dyn ComponentRemover> {
        Box::new(TypedRemover::<T>(std::marker::PhantomData))
    }
}

/// Clone implementation for boxed trait objects.
impl Clone for Box<dyn ComponentRemover> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

/// Message that removes multiple component types from an entity.
/// 
/// # Example
/// ```
/// // Remove a single component
/// let msg = RemoveComponents::single::<Transform>(entity);
/// 
/// // Remove multiple components
/// let msg = RemoveComponents::new(entity)
///     .with::<Transform>()
///     .with::<Visibility>()
///     .with::<MeshMaterial3d<StandardMaterial>>();
/// ```
#[derive(Clone)]
pub struct RemoveComponents {
    pub entity: Entity,
    removers: Vec<Box<dyn ComponentRemover>>,
}

impl RemoveComponents {
    /// Creates a new RemoveComponents message for the given entity.
    pub fn new(entity: Entity) -> Self {
        Self {
            entity,
            removers: Vec::new(),
        }
    }

    /// Adds a component type to be removed (builder pattern).
    pub fn with<T: Component>(mut self) -> Self {
        self.removers
            .push(Box::new(TypedRemover::<T>(std::marker::PhantomData)));
        self
    }

    /// Convenience method to create a message that removes a single component type.
    pub fn single<T: Component>(entity: Entity) -> Self {
        Self::new(entity).with::<T>()
    }

    /// Send this message to the world by removing all components from the target entity.
    pub fn send_to_world(&self, world: &mut World) {
        if let Ok(mut entity_mut) = world.get_entity_mut(self.entity) {
            for remover in &self.removers {
                remover.remove(&mut entity_mut);
            }
        }
    }
}

// impl WorldMessage for RemoveComponents {
//     fn send_to_world(
//         &self,
//         world: &mut World,
//         _event_type: &ContactEventType,
//         _entity_interacting_with_collider: Entity,
//     ) {
//         if let Ok(mut entity_mut) = world.get_entity_mut(self.entity) {
//             for remover in &self.removers {
//                 remover.remove(&mut entity_mut);
//             }
//         }
//     }

//     fn clone_box(&self) -> Box<dyn WorldMessage> {
//         Box::new(self.clone())
//     }
// }

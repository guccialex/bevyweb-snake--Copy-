


pub use super::DialogueIdentifier;


use crate::*;


//how can i use colliders?
//an event is sent every time the player enters a collider, then the dialogue system reads for it?
//just one thing that checks events


//maybe entities with colliders, they get things that say
//this is the component that is used so that when the player is in the collider, the text is displayed
#[derive(Clone, Component)]
#[require(Collider)]
pub struct DialogueComponent{
    identifier: DialogueIdentifier,
    page_index: usize,
    displaying: bool,
    on_end_message: Option<WorldEvent>,
    delete_dialogue_on_end: bool,
}
impl DialogueComponent{

    pub fn from_dialogue_id(identifier: DialogueIdentifier) -> Self{
        DialogueComponent{
            identifier,
            page_index: 0,
            displaying: false,
            on_end_message: None,
            delete_dialogue_on_end: true,
        }
    }

    fn get_current_text(&self) -> Option<String>{
        self.identifier.get_text().get(self.page_index).cloned()
    }
    
    fn total_pages(&self) -> usize {
        self.identifier.get_text().len()
    }
    
    fn is_last_page(&self) -> bool {
        self.page_index >= self.total_pages().saturating_sub(1)
    }
}







#[derive(Clone, Event)]
pub struct DialogueComponentTextDisplayUpdated(pub Entity, pub bool);
fn update_displayed_text(
    mut dialogue_component: Query<(Entity, &DialogueComponent), Changed<DialogueComponent>>,
    mut message_writer: MessageWriter<UpdateEntityTextDisplay>,
    mut commands: Commands,
) {

    for (entity, dialogue_component) in dialogue_component{

        let mut text = dialogue_component.get_current_text();
        if dialogue_component.displaying == false{
            text = None;
        }

        message_writer.write( UpdateEntityTextDisplay{entity, text });
    }
}



fn update_dialogue_component_text_display(
    update: On<DialogueComponentTextDisplayUpdated>,

    mut dialogue_component_entities: Query<(Entity, &mut DialogueComponent)>,
    mut commands: Commands,
) {
    let target = update.0;
    let should_display = update.1;

    if let Ok((_, mut dialogue_component)) = dialogue_component_entities.get_mut(target){
        dialogue_component.displaying = should_display;
        
        // Reset to first page when dialogue starts displaying
        if should_display {
            dialogue_component.page_index = 0;
        }
    }
}



fn advance_dialogue_on_input(
    input_state: Res<GameInputState>,
    mut dialogue_query: Query<(Entity, &mut DialogueComponent)>,
    mut commands: Commands,
) {
    // Check if advance button was pressed
    if !input_state.is_just_pressed(GameAction::Advance) {
        return;
    }

    // Find all displaying dialogues and advance them
    for (entity, mut dialogue) in dialogue_query.iter_mut() {
        if !dialogue.displaying {
            continue;
        }

        // Check if we're on the last page
        if dialogue.is_last_page() {
            // Hide the dialogue
            dialogue.displaying = false;
            
            // Trigger the on_end_message if configured
            if let Some(world_event) = dialogue.on_end_message.clone() {
                commands.spawn(world_event);
            }
        } else {
            // Move to next page
            dialogue.page_index += 1;
        }
    }
}



fn attach_triggers_to_dialogue_data(
    mut commands: Commands,
    to_attach_to_dialogue_block: Query<(Entity, &DialogueComponent), Added<DialogueComponent>>,
) {
    // When a new DialogueComponent is added, attach trigger children to the entity
    for (entity, dialogue_component) in to_attach_to_dialogue_block.iter() {
        let mut trigger_entities = Vec::new();
        
        // Add child trigger for Enter event (show dialogue)
        let enter_trigger = commands.spawn((
            WorldEvent::DialogueComponentTextDisplayUpdated(
                DialogueComponentTextDisplayUpdated(entity, true)
            ),
            TriggerMessageOnContactEvent::new(
                ContactEventType::Enter,
                ContactEventFilter::Player,
            ),
        )).id();
        trigger_entities.push(enter_trigger);
        
        // Add child trigger for Exit event (hide dialogue)
        let exit_trigger = commands.spawn((
            WorldEvent::DialogueComponentTextDisplayUpdated(
                DialogueComponentTextDisplayUpdated(entity, false)
            ),
            TriggerMessageOnContactEvent::new(
                ContactEventType::Exit,
                ContactEventFilter::Player,
            ),
        )).id();
        trigger_entities.push(exit_trigger);


        
        // Make them children of the dialogue entity
        commands.entity(entity).add_children(&trigger_entities);
        
        // Build the on_end_message: despawn the dialogue entity + all trigger entities
        let mut entities_to_despawn = vec![entity];
        entities_to_despawn.extend(&trigger_entities);
        let on_end_message = Some(WorldEvent::DespawnEntities(
            DespawnEntities::new(entities_to_despawn)
        ));
        
        // Update the DialogueComponent with trigger entities and on_end_message
        let mut updated_dialogue = dialogue_component.clone();
        updated_dialogue.on_end_message = on_end_message;
        
        commands.entity(entity).insert(updated_dialogue);


    }
}




use crate::*;
use super::DialogueComponent;


#[derive(Clone)]
pub enum DialogueIdentifier{
    SnakeSisterIntro,
    Instructions1,
}
impl DialogueIdentifier{
    pub fn get_text(&self) -> Vec<String> {
        match self {
            DialogueIdentifier::SnakeSisterIntro => vec!["Hey".to_string()],
            DialogueIdentifier::Instructions1 => vec![
                "If you move into something which is saturated, you will move upwards.".to_string(),
                "This includes parts of your tail. If you eat a piece of cake you will gain another segment of tail.".to_string(),
            ],
        }
    }

}

//     "There are only like five rules to how this works, the first two you already know".to_string()
//     "So besides those, the third is, if you move into something which isn't greyscale, you'll move upwards.".to_string()
//     "The fourth is, your head can only be suspended in the air for like three squares, at which point your face will turn black, and the next move, if it isn't into a wall or onto something solid, will be down.".to_string()
//     "Pressing Q and E rotates the camera. W toggles the angle. 2 zooms in and out. It's possible to get trapped, and pressing K respawns you,".to_string()
//     "I would like for you to succeed, but this isn't the point for me to stress of cheer. If you can't do this, the rest is pretty determinate".to_string()

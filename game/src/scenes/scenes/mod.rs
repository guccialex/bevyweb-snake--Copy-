use crate::*;
use bevy::prelude::*;
// use rand::prelude::*;
use rand::rngs::StdRng;

use super::Scene;


macro_rules! tf {
    ($x:expr, $y:expr, $z:expr) => {
        Transform::from_xyz($x as f32, $y as f32, $z as f32)
    };
}


#[macro_export]
macro_rules! spawn_with_children {
    // The new, more flexible matcher for any tuple of SystemParams.
    // Example: spawn_with_children!(world, parent, using (Commands, ResMut<Assets<Mesh>>), |(mut commands, mut meshes), parent| { ... });
    ($world:expr, $parent:expr, using ($($param:ty),+), |$vars:pat, $parent_builder:ident| $body:block) => {
        {
            let mut system_state: SystemState<($($param,)+)> = SystemState::new($world);
            let $vars = system_state.get_mut($world);

            let mut parent_entity = $world.entity_mut($parent);
            parent_entity.with_children(|$parent_builder| {
                $body
            });

            system_state.apply($world);
        }
    };

}

#[macro_export]
macro_rules! with_system_states {
    ($world:expr, using ($($param:ty),+), |$vars:pat_param| $body:block) => {
        {
            let mut system_state: SystemState<($($param,)+)> = SystemState::new($world);
            let $vars = system_state.get_mut($world);
            $body
            system_state.apply($world);
        }
    };
}

mod climb_tube;
pub use climb_tube::ClimbTubeScene;

mod custom;
pub use custom::MyCustomScene;

mod get_across;
pub use get_across::GetAcrossScene;

mod scale_randomly_patterned_wall;
pub use scale_randomly_patterned_wall::ScaleRandomlyPatternedWallScene;

mod tree_scene;
pub use tree_scene::TreeScene;

mod start;
pub use start::StartScene;

mod mosey_upwards;
pub use mosey_upwards::MoseyUpwardsScene;

mod step_limit_challenges;
pub use step_limit_challenges::StepLimitChallengesScene;

mod trial;
pub use trial::TrialScene;

mod snow;
pub use snow::*;

mod scene_utils;
pub use scene_utils::*;

mod tail_eater;
pub use tail_eater::TailEaterScene;

mod human_trial;
pub use human_trial::HumanTrialScene;


mod snake;


/*
challenge ideas, something that requires you to make that bridge

get to height



challenges, scenes, fun things to do:
start, you're in the bottom, the walls are scalable, there are cakes at different heights, you take them all and then when you have enough you scale to teh top
get to the top, no more cakes, randomly arranged blocks that you use to get to the end, in a staircase manner
then you get past that, and it cuts your tail off so its just your head again, and a very wide open plane
it's a long floor corridor, and then you have to race down it, there are obstacles in the way, and things you have to get over, while being chased
you save checkpoint, and while still being chased, have to climb up a round tube again. This time, you have to do it quick, and have to adopt the strategy of staying in the air as you maneuver upwards
you go back to your tails, they're not made of green blocks, they're writhing in a way that other things haven't been
*/

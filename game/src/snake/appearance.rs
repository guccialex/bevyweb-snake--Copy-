use super::components::{Snake, SnakePart};
use crate::utils;
use bevy::prelude::*;

fn collect_subtree(root: Entity, children: Query<&Children>) -> Vec<Entity> {
    // Depth-first traversal collecting root and all descendants of `root`
    let mut out = Vec::new();
    let mut stack = vec![root];

    while let Some(entity) = stack.pop() {
        out.push(entity);

        if let Ok(kids) = children.get(entity) {
            // push in reverse to preserve natural child order in the resulting DFS
            for child in kids.iter().rev() {
                stack.push(child);
            }
        }
    }

    out
}

pub fn shade_snake_head_by_support_until_collapse(
    snakes: Query<&Snake>,
    _snake_parts: Query<(Entity, &Children), With<SnakePart>>,
    children: Query<&Children>,
    entity_to_materials: Query<(&MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for snake in snakes.iter() {
        let until_collapse = snake.until_collapse();

        let default_color = Color::srgb(0.0, 0.0, 0.0);

        // Map until_collapse to a color
        let target = if until_collapse <= 0 {
            // 0 -> dark gray
            Color::srgb(0.3, 0.3, 0.3)
        } else if until_collapse == 1 {
            // 1 -> orange-ish
            Color::srgb(245. / 255., 185. / 255., 90. / 255.)
        } else if until_collapse == 2 {
            // 2 -> yellow
            Color::srgb(208. / 255., 255. / 255., 0.0)
        } else {
            // 3+ -> green
            Color::srgb(51. / 255., 204. / 255., 51. / 255.)
        };

        let color = default_color.mix(&target, 0.8);

        // Shade the entire head hierarchy
        if let Some(&snake_head) = snake.snake_chain.first() {
            let targets = collect_subtree(snake_head, children);

            for entity in targets {
                if let Ok(material_handle) = entity_to_materials.get(entity) {
                    if let Some(mat) = materials.get_mut(&material_handle.0) {
                        mat.base_color = color;
                    }
                }
            }
        }
    }
}

/// Shade each segment of the snake chain by position (gradient with special colors for near-head/tail).
pub fn shade_snake_chain_by_position(
    snakes: Query<&Snake>,
    following_snake_parts: Query<&MeshMaterial3d<StandardMaterial>, With<SnakePart>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let colors = [
        Color::srgb(1.0, 0.5, 1.0), // Pink
        Color::srgb(1.0, 0.3, 0.3), // Red
        Color::srgb(1.0, 0.7, 0.3), // Orange
        Color::srgb(1.0, 1.0, 0.4), // Yellow
    ];
    const SPLIT_VALUE: f32 = 8.0;

    for snake in snakes.iter() {
        let last_index = snake.snake_chain.len().saturating_sub(1);

        for (index, &part_entity) in snake.snake_chain.iter().enumerate() {
            if let Ok(material_handle) = following_snake_parts.get(part_entity) {
                if let Some(material) = materials.get_mut(material_handle) {
                    let color = if index == 1 || index == last_index {
                        Color::srgb(0.6, 0.6, 0.8)
                    } else {
                        let float_index = index as f32 / SPLIT_VALUE;
                        let color_segment = float_index as usize;
                        let t = float_index.fract();

                        if color_segment < colors.len() - 1 {
                            utils::get_as_color(colors[color_segment], colors[color_segment + 1], t)
                        } else {
                            // Ping-pong between yellow and orange
                            let ping_pong_t = (float_index - (colors.len() - 1) as f32).fract();
                            let t_val = 1.0 - (ping_pong_t * 2.0 - 1.0).abs(); // goes 0 -> 1 -> 0
                            utils::get_as_color(
                                colors[colors.len() - 1],
                                colors[colors.len() - 2],
                                t_val,
                            )
                        }
                    };
                    material.base_color = color;
                }
            }
        }
    }
}

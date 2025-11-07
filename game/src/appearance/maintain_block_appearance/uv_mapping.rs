use bevy::math::{Vec2, Vec3};

/// UV mapper that converts world positions to texture coordinates
#[derive(Clone, Debug)]
pub struct UvMapper {
    settings: PlanarWrapSettings,
}

impl UvMapper {
    /// Create a new UV mapper with default planar wrap settings
    pub fn new() -> Self {
        Self {
            settings: PlanarWrapSettings::default(),
        }
    }

    /// Create a UV mapper with custom planar wrap settings
    fn with_planar_wrap(origin: Vec3, direction: Vec3, x_scale: f32, y_scale: f32) -> Self {
        Self {
            settings: PlanarWrapSettings::new(origin, direction, x_scale, y_scale),
        }
    }

    /// Map a world position to UV coordinates
    pub fn world_to_uv(&self, world_position: Vec3) -> Vec2 {
        self.settings.map_world_position(world_position)
    }

    /// Get the U-axis for the UV projection (tangent direction)
    pub fn get_u_axis(&self) -> Vec3 {
        self.settings.get_u_axis()
    }

    /// Get the V-axis for the UV projection (bitangent direction)
    pub fn get_v_axis(&self) -> Vec3 {
        self.settings.get_v_axis()
    }

    /// Get the projection direction (normal to the projection plane)
    fn get_projection_direction(&self) -> Vec3 {
        self.settings.direction
    }
}

impl Default for UvMapper {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Debug)]
struct PlanarWrapSettings {
    origin: Vec3,
    direction: Vec3,
    x_scale: f32,
    y_scale: f32,
}

impl Default for PlanarWrapSettings {
    fn default() -> Self {
        Self::new(
            Vec3::ZERO,
            Vec3::new(-0.5, -0.8, -0.3).normalize(),
            50.0,
            50.0,
        )
    }
}

impl PlanarWrapSettings {
    fn new(origin: Vec3, direction: Vec3, x_scale: f32, y_scale: f32) -> Self {
        // Normalize and validate direction
        let direction = if direction.length_squared() > f32::EPSILON {
            direction.normalize()
        } else {
            Vec3::Z
        };

        // Validate scales (ensure non-zero)
        let x_scale = if x_scale.abs() > f32::EPSILON {
            x_scale
        } else {
            1.0
        };
        let y_scale = if y_scale.abs() > f32::EPSILON {
            y_scale
        } else {
            1.0
        };

        Self {
            origin,
            direction,
            x_scale,
            y_scale,
        }
    }

    fn get_u_axis(&self) -> Vec3 {
        // Compute U-axis perpendicular to direction
        let helper = if self.direction.x.abs() < 0.9 {
            Vec3::X
        } else {
            Vec3::Y
        };
        self.direction.cross(helper).normalize()
    }

    fn get_v_axis(&self) -> Vec3 {
        // Compute V-axis perpendicular to both direction and U-axis
        let u_axis = self.get_u_axis();
        u_axis.cross(self.direction).normalize()
    }

    fn map_world_position(&self, world_position: Vec3) -> Vec2 {
        let relative = world_position - self.origin;
        let u_axis = self.get_u_axis();
        let v_axis = self.get_v_axis();

        // Project the relative position onto the plane axes
        let u = relative.dot(u_axis) / self.x_scale;
        let v = relative.dot(v_axis) / self.y_scale;

        Vec2::new(u, v)
    }
}

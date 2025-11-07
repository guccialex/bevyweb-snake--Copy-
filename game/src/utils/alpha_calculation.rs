use bevy::prelude::*;

// Cylinder fade (between camera and focus)
const CYL_INV_THICKNESS: f32 = 0.7;
const CYL_VIS_THICKNESS: f32 = 2.0;
const CYL_EXTRA_AT_CAMERA: f32 = 3.0;
const CYL_INV_LENGTH_FRAC: f32 = 0.8;
const CYL_VIS_LENGTH_FRAC: f32 = 0.98;

/// Cylindrical fade calculation between camera and its target focus.
///
/// Alpha is computed as the max of:
/// - radial fade (distance to axis between invisible/visible thickness)
/// - axial fade (distance along axis between invisible/visible length)
///
/// Inside "invisible" is 0, beyond "visible" is 1.
pub struct AlphaCalculation {
    /// Radial distance to axis: <= this -> alpha 0.
    cylinder_invisible_thickness: f32,
    /// Radial distance to axis: >= this -> alpha 1.
    cylinder_visible_thickness: f32,
    /// Extra thickness multiplier applied at the camera end (tapers to 1.0 at the front).
    extra_thickness_at_camera: f32,
    /// Axial distance from camera: <= this -> alpha 0.
    cylinder_invisible_length: f32,
    /// Axial distance from camera: >= this -> alpha 1.
    cylinder_visible_length: f32,
}

impl AlphaCalculation {
    /// Construct default fade parameters for a given camera distance.
    pub fn for_distance(distance: f32) -> Self {
        Self {
            cylinder_invisible_thickness: CYL_INV_THICKNESS,
            cylinder_visible_thickness: CYL_VIS_THICKNESS,
            extra_thickness_at_camera: CYL_EXTRA_AT_CAMERA,
            cylinder_invisible_length: distance * CYL_INV_LENGTH_FRAC,
            cylinder_visible_length: distance * CYL_VIS_LENGTH_FRAC,
        }
    }

    /// Compute alpha for an object in a camera->target cylinder.
    ///
    /// radial = distance to axis; axial = clamped distance along axis.
    /// Map [invisible, visible] to [0,1] per axis; final alpha = max(radial, axial).
    pub fn get_alpha_of_object(
        &self,
        camera_transform: &Transform,
        object_pos: Vec3,
        distance_to_keep: f32,
    ) -> f32 {
        let cam_pos = camera_transform.translation;
        let forward: Vec3 = camera_transform.forward().into();
        let target_pos = cam_pos + forward * distance_to_keep;

        // Direction and length from camera to target
        let line_dir = target_pos - cam_pos;
        let line_len = line_dir.length();
        let line_len_sq = line_len * line_len;

        if line_len_sq <= f32::EPSILON {
            return 1.0; // Degenerate ray; fully visible to avoid division issues.
        }

        // Project object onto the camera->target line.
        let to_point = object_pos - cam_pos;
        let t = to_point.dot(line_dir) / line_len_sq; // param along the line (unclamped)
        let closest_point = cam_pos + line_dir * t;

        // Radial (thickness) distance from the line.
        let radial_dist = object_pos.distance(closest_point);

        // Axial distance from the camera along the line, clamped to [0, distance_to_keep].
        let axial_dist = (t * line_len).clamp(0.0, distance_to_keep);

        // Thickness multiplier: larger near camera, tapering to 1.0 at the target.
        let denom = if distance_to_keep > 0.0 {
            distance_to_keep
        } else {
            1.0
        };
        let axial_fraction = (axial_dist / denom).clamp(0.0, 1.0);
        let thickness_multiplier =
            1.0 + (self.extra_thickness_at_camera - 1.0) * (1.0 - axial_fraction);

        // Scale radial thresholds by the multiplier.
        let inv_thickness = self.cylinder_invisible_thickness * thickness_multiplier;
        let vis_thickness = self.cylinder_visible_thickness * thickness_multiplier;

        // Map within [invisible, visible] ranges -> [0, 1]
        let radial_alpha = if radial_dist <= inv_thickness {
            0.0
        } else if radial_dist >= vis_thickness {
            1.0
        } else {
            (radial_dist - inv_thickness) / (vis_thickness - inv_thickness)
        };

        let axial_alpha = if axial_dist <= self.cylinder_invisible_length {
            0.0
        } else if axial_dist >= self.cylinder_visible_length {
            1.0
        } else {
            (axial_dist - self.cylinder_invisible_length)
                / (self.cylinder_visible_length - self.cylinder_invisible_length)
        };

        // Combine fades: max(radial, axial).
        radial_alpha.max(axial_alpha).clamp(0.0, 1.0)
    }
}

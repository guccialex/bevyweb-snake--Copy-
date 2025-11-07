use bevy::math::Vec3;

/// Configuration for block mesh structure
pub struct MeshConfig;

impl MeshConfig {
    pub const VERTICES_PER_BLOCK: usize = 24;
    pub const INDICES_PER_BLOCK: usize = 36;
    pub const DEFAULT_BLOCK_CAPACITY: usize = 2600;

    /// Local vertex positions for a unit cube centered at origin
    pub const LOCAL_VERTICES: [[f32; 3]; Self::VERTICES_PER_BLOCK] = [
        // +X face
        [0.5, -0.5, -0.5],
        [0.5, 0.5, -0.5],
        [0.5, 0.5, 0.5],
        [0.5, -0.5, 0.5],
        // -X face
        [-0.5, -0.5, 0.5],
        [-0.5, 0.5, 0.5],
        [-0.5, 0.5, -0.5],
        [-0.5, -0.5, -0.5],
        // +Y face
        [-0.5, 0.5, 0.5],
        [0.5, 0.5, 0.5],
        [0.5, 0.5, -0.5],
        [-0.5, 0.5, -0.5],
        // -Y face
        [-0.5, -0.5, -0.5],
        [0.5, -0.5, -0.5],
        [0.5, -0.5, 0.5],
        [-0.5, -0.5, 0.5],
        // +Z face
        [-0.5, -0.5, 0.5],
        [0.5, -0.5, 0.5],
        [0.5, 0.5, 0.5],
        [-0.5, 0.5, 0.5],
        // -Z face
        [0.5, -0.5, -0.5],
        [-0.5, -0.5, -0.5],
        [-0.5, 0.5, -0.5],
        [0.5, 0.5, -0.5],
    ];

    /// Normal vectors for each vertex
    pub const LOCAL_NORMALS: [[f32; 3]; Self::VERTICES_PER_BLOCK] = [
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
    ];

    /// Index buffer for cube faces (2 triangles per face)
    pub const LOCAL_INDICES: [u32; Self::INDICES_PER_BLOCK] = [
        0, 1, 2, 0, 2, 3, // +X
        4, 5, 6, 4, 6, 7, // -X
        8, 9, 10, 8, 10, 11, // +Y
        12, 13, 14, 12, 14, 15, // -Y
        16, 17, 18, 16, 18, 19, // +Z
        20, 21, 22, 20, 22, 23, // -Z
    ];
}

/// Configuration for mesh editing behavior
pub struct MeshEditConfig;

impl MeshEditConfig {
    pub const JITTER_AMOUNT: f32 = 0.06;
    pub const BROAD_CELL_GROUPING: i32 = 3;
}

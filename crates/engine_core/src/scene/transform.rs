//! Where entities are placed in the world: [`Transform2D`].
//!
//! Re-exported as `scene::Transform2D`. This file is an internal part of the
//! [`scene`](super) module.

use serde::{Deserialize, Serialize};

/// Maps an entity's local coordinates to world coordinates.
///
/// All Transforms are applied in the following order:
///
/// Scale -> Rotation -> Translation
#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transform2D {
    /// The entity's local origin in world coordinates.
    pub translation: [f32; 2],
    /// Counter-clockwise positive radians around the local origin.
    pub rotation: f32,
    /// A scaling factor along the entity's own x and y axes.
    pub scale: [f32; 2],
}

impl Transform2D {
    /// The identity transform: maps local coordinates to the same world coordinates.
    pub const IDENTITY: Self = Self::new([0., 0.], 0., [1., 1.]);

    /// Constructs a new `Transform2D`.
    pub const fn new(translation: [f32; 2], rotation: f32, scale: [f32; 2]) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }
}

impl Default for Transform2D {
    /// Returns the identity transform.
    fn default() -> Self {
        Self::IDENTITY
    }
}

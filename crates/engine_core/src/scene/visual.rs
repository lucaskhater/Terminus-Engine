//! How entities look: [`Visual`].
//!
//! Visuals are descriptions only. Nothing here loads images or draws anything;
//! the renderer reads these descriptions and decides how to draw them.
//!
//! Re-exported as `scene::Visual`. This file is an internal part of the
//! [`scene`](super) module.

use crate::color::Rgba8;
use serde::{Deserialize, Serialize};

/// Local space data describing how an entity ([`super::Entity`]) looks. To be handled by the renderer.
///
/// Sizes in world units before scaling. Rotation and scaling apply on top.
///
/// Every variant is centered on the local origin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Visual {
    Rect {
        /// Full width and height of the rectangle.
        shape: [f32; 2],
        /// Fill color ([`Rgba8`])
        color: Rgba8,
    },

    Circle {
        /// Radius in world units before scaling.
        radius: f32,
        /// Fill color ([`Rgba8`])
        color: Rgba8,
    },

    Sprite {
        /// Reference to a texture, relative to the project's asset root.
        ///
        /// Nothing is loaded at this point; the platform layer resolves that later.
        ///
        /// Uses / separators for all systems.
        texture: String,
        /// Size in world units to which the image is stretched.
        ///
        /// Aspect ratio is stretched as given.
        size: [f32; 2],
    },
}

impl Visual {
    /// Constructs a [`Visual::Rect`].
    pub const fn rect(shape: [f32; 2], color: Rgba8) -> Self {
        Self::Rect { shape, color }
    }

    /// Constructs a [`Visual::Circle`].
    pub const fn circle(radius: f32, color: Rgba8) -> Self {
        Self::Circle { radius, color }
    }

    /// Constructs a [`Visual::Sprite`].
    pub fn sprite(texture: String, size: [f32; 2]) -> Self {
        Self::Sprite { texture, size }
    }
}

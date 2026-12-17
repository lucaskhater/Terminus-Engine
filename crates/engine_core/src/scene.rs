use crate::color::Rgba8;
use serde::{Deserialize, Serialize};

// ================== EntityId ==================

/// 64 bit unique entity id.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntityId(u64);

impl EntityId {
    /// Constructs an `EntityId` from a u64.
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Returns the u64 wrapped by [`EntityId`].
    pub const fn as_u64(&self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// ================== Transform2D ==================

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

// ================== Visual ==================

/// Local space data describing how an [`Entity`] looks. To be handled by the renderer.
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

// ================== Entity ==================

/// One object in the scene. An identity plus data, with no behaviour of its own.
///
/// Behavior lives in systems that read [`Scene`], not its individual objects.
///
/// Should only be created by [`Scene::spawn`], as [`Scene`] is responsible for handing out ids.
///
/// Contains no referrences to other entities. Entities should be referred to by [`EntityId`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    /// A 64 bit id of type [`EntityId`].
    id: EntityId,
    /// Data regarding the translation, rotation and scaling of an entity ([`Transform2D`]).
    pub transform: Transform2D,
    /// An [`Option`] of type [`Visual`].\
    /// An entity without a [`Visual`] is not drawn, but still exists and takes part in the simulation.
    pub visual: Option<Visual>,
}

impl Entity {
    /// Constructs an `Entity`.
    ///
    /// Is `pub(crate)`, an entity should be created with [`Scene::spawn`].
    pub(crate) fn new(id: EntityId, transform: Transform2D, visual: Option<Visual>) -> Self {
        Self {
            id,
            transform,
            visual,
        }
    }

    /// Returns the entity's unique id of type [`EntityId`].
    ///
    /// Stable for the entity's whole life. Despawning never lets the same ID be handed out again.
    ///
    /// Only meaningful inside its own [`Scene`].
    pub const fn id(&self) -> EntityId {
        self.id
    }
}

// ================== Scene ==================

/// One place in a game, such as a level, and all the entities in it.
///
/// An [`Entity`] is created with [`Scene::spawn`], which gives each one a new
/// [`EntityId`]. Use that ID to find the entity again later.
///
/// # Invariants
///
/// - Every entity has a unique ID.
/// - Entities are stored in ascending ID order.
/// - IDs are never reused: the next ID is always higher than every ID handed
///   out before.
///
/// Code outside this module can change an entity's data, but never its ID,
/// so these rules always hold.
///
/// # Examples
///
/// ```
/// use engine_core::scene::{Scene, Transform2D};
///
/// let mut scene = Scene::new();
/// let player = scene.spawn(Transform2D::IDENTITY, None);
/// let wall = scene.spawn(Transform2D::new([5.0, 0.0], 0.0, [1.0, 1.0]), None);
/// assert_ne!(player, wall);
///
/// // Move the player one unit up.
/// scene.entity_mut(player).unwrap().transform.translation = [0.0, 1.0];
/// assert_eq!(scene.entity(player).unwrap().transform.translation, [0.0, 1.0]);
/// ```
#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    /// A vector containing all the entities in the scene.
    entities: Vec<Entity>,
    /// The id of the next entity to be constructed.
    next_id: EntityId,
}

impl Scene {
    /// Constructs a new empty `Scene`.
    ///
    /// Always initiates entity ids at 0.
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            next_id: EntityId::new(0),
        }
    }

    /// Spawns a new [`Entity`] in the scene with the next available id.
    ///
    /// Returns the id of the new [`Entity`].
    ///
    /// Ids increment by 1 every time a new [`Entity`] is spawned.
    pub fn spawn(&mut self, transform: Transform2D, visual: Option<Visual>) -> EntityId {
        let id = self.next_id;
        let entity = Entity::new(id, transform, visual);
        self.entities.push(entity);
        self.next_id = EntityId::new(self.next_id.as_u64() + 1);
        id
    }

    /// Finds an [`Entity`] in the `Scene` by id.
    ///
    /// Returns an [`Option`] to an immutable reference to the [`Entity`].
    ///
    /// Returns [`None`] if the [`Entity`] is not found.
    ///
    /// Linear search -> O(n)
    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    /// Finds an [`Entity`] in the `Scene` by id.
    ///
    /// Returns an [`Option`] to a mutable reference to the [`Entity`].
    ///
    /// Returns [`None`] if the [`Entity`] is not found.
    ///
    /// Linear search -> O(n)
    pub fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    /// Returns an immutable reference to each [`Entity`] in the `Scene` in ascending
    /// id order.
    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    /// Returns a mutable reference to each [`Entity`] in the `Scene` in ascending
    /// id order.
    pub fn entities_mut(&mut self) -> &mut [Entity] {
        &mut self.entities
    }
}

impl Default for Scene {
    /// Constructs an empty `Scene`.
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;

//! Scenes: the places in your game, and the things inside them.
//!
//! A *scene* is one place in a game: a level, the title screen, a test arena.
//! Going to the next level means loading a different scene.
//!
//! The things inside a scene are *entities*: the player, an enemy, a wall,
//! a coin. Each entity has a [`Transform2D`] (where it is) and optionally a
//! [`Visual`] (what it looks like).
//!
//! A scene is pure data. It does not draw itself and it does not run game
//! rules. Other parts of the engine *read* it to draw a frame, and the
//! simulation *updates* it. Because it is only data, a scene can be saved to
//! a file, loaded back, inspected in an editor, or simulated without a window.
//!
//! Things that belong to the whole game rather than one place (settings, a
//! score kept across levels) are not part of a scene.
//!
//! # Coordinates
//!
//! - The world is y-up: positive x goes right, positive y goes up.
//! - Distances and sizes are in world units. A camera decides how world units
//!   map to pixels on screen.
//! - Angles are in radians, counter-clockwise positive.

mod transform;
mod visual;

use serde::{Deserialize, Serialize};
pub use transform::Transform2D;
pub use visual::Visual;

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

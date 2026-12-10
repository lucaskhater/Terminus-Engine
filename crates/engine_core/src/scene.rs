// EntityId

use crate::color::Rgba8;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct EntityId(u64);

impl EntityId {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn as_u64(&self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// Transform2D

#[derive(Debug, Copy, Clone)]
pub struct Transform2D {
    pub translation: [f32; 2],
    pub rotation: f32,
    pub scale: [f32; 2],
}

impl Transform2D {
    pub const fn new(translation: [f32; 2], rotation: f32, scale: [f32; 2]) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            translation: [0.0, 0.0],
            rotation: 0.0,
            scale: [1.0, 1.0],
        }
    }
}

// Visual

#[derive(Debug, Clone)]
pub enum Visual {
    Rect { shape: [f32; 2], color: Rgba8 },
    Circle { radius: f32, color: Rgba8 },
    Sprite { texture: String, size: [f32; 2] },
}

impl Visual {
    pub const fn rect(shape: [f32; 2], color: Rgba8) -> Self {
        Self::Rect { shape, color }
    }

    pub const fn circle(radius: f32, color: Rgba8) -> Self {
        Self::Circle { radius, color }
    }

    pub fn sprite(texture: String, size: [f32; 2]) -> Self {
        Self::Sprite { texture, size }
    }
}

// Entity

#[derive(Debug, Clone)]
pub struct Entity {
    id: EntityId,
    pub transform: Transform2D,
    pub visual: Option<Visual>,
}

impl Entity {
    pub(crate) fn new(id: EntityId, transform: Transform2D, visual: Option<Visual>) -> Self {
        Self {
            id,
            transform,
            visual,
        }
    }

    pub const fn id(&self) -> EntityId {
        self.id
    }
}

// Scene

#[derive(Debug)]
pub struct Scene {
    entities: Vec<Entity>,
    next_id: EntityId,
}

impl Scene {
    pub fn new() -> Self {
        Self {
            entities: Vec::new(),
            next_id: EntityId::new(0),
        }
    }

    pub fn spawn(&mut self, transform: Transform2D, visual: Option<Visual>) -> EntityId {
        let id = self.next_id;
        let entity = Entity::new(id, transform, visual);
        self.entities.push(entity);
        self.next_id = EntityId::new(self.next_id.as_u64() + 1);
        id
    }

    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    pub fn entity_mut(&mut self, id: EntityId) -> Option<&mut Entity> {
        self.entities.iter_mut().find(|e| e.id == id)
    }

    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    pub fn entities_mut(&mut self) -> &mut [Entity] {
        &mut self.entities
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            entities: Vec::new(),
            next_id: EntityId::new(0),
        }
    }
}

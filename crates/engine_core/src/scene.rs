use crate::color::Rgba8;
use serde::{Deserialize, Serialize};

// EntityId

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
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

#[derive(Debug, PartialEq, Serialize, Deserialize)]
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

// Unit Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seq_id_gen() {
        let mut scene = Scene::new();
        let transform = Transform2D::new([0., 0.], 0., [1., 1.]);
        let black = Rgba8::new(0, 0, 0, 255);
        let rect = Visual::rect([1., 1.], black);

        let n = 100;
        for i in 0..n {
            let id = scene.spawn(transform, Some(rect.clone()));
            assert_eq!(id, EntityId::new(i));
        }

        assert_eq!(scene.entities().len(), n as usize);
    }

    #[test]
    fn lookup_hits() {
        let mut scene = Scene::new();
        let transform = Transform2D::new([0., 0.], 0., [1., 1.]);
        let black = Rgba8::new(0, 0, 0, 255);
        let rect = Visual::rect([1., 1.], black);

        let n = 100;
        for _ in 0..n {
            scene.spawn(transform, Some(rect.clone()));
        }

        for i in 0..n {
            let entity = scene.entity(EntityId::new(i));
            assert!(entity.is_some());
            assert_eq!(entity.unwrap().id(), EntityId::new(i));
        }

        for i in 0..n {
            let entity = scene.entity_mut(EntityId::new(i));
            assert!(entity.is_some());
            assert_eq!(entity.unwrap().id(), EntityId::new(i));
        }
    }

    #[test]
    fn lookup_misses() {
        let mut scene = Scene::new();
        let mut empty = Scene::new();
        let transform = Transform2D::new([0., 0.], 0., [1., 1.]);
        let black = Rgba8::new(0, 0, 0, 255);
        let rect = Visual::rect([1., 1.], black);

        let n = 100;
        let m = 50;
        for _ in 0..m {
            scene.spawn(transform, Some(rect.clone()));
        }

        for i in m..n {
            let entity = scene.entity(EntityId::new(i));
            assert!(entity.is_none());
            let entity = scene.entity_mut(EntityId::new(i));
            assert!(entity.is_none());
        }

        for i in 0..n {
            let entity = empty.entity(EntityId::new(i));
            assert!(entity.is_none());
            let entity = empty.entity_mut(EntityId::new(i));
            assert!(entity.is_none());
        }
    }

    #[test]
    fn lookup_mutability() {
        let mut scene = Scene::new();
        let transform = Transform2D::new([0., 0.], 0., [1., 1.]);
        let other_transform = Transform2D::new([1., 1.], std::f32::consts::PI, [0.5, 0.5]);
        let black = Rgba8::new(0, 0, 0, 255);
        let white = Rgba8::new(255, 255, 255, 255);
        let rect = Visual::rect([1., 1.], black);
        let circle = Visual::circle(1., white);

        let n = 100;
        for _ in 0..n {
            scene.spawn(transform, Some(rect.clone()));
        }

        for i in 0..n {
            if let Some(entity) = scene.entity_mut(EntityId::new(i)) {
                entity.transform = other_transform;
                entity.visual = Some(circle.clone());
            } else {
                panic!("Expected Some(&mut Entity) for EntityId({i}), got None.");
            }
        }

        let entities = scene.entities();
        for entity in entities {
            assert_eq!(entity.transform, other_transform);
            assert_eq!(entity.visual, Some(circle.clone()));
        }
    }

    #[test]
    fn bulk_mutability() {
        let mut scene = Scene::new();
        let transform = Transform2D::new([0., 0.], 0., [1., 1.]);
        let other_transform = Transform2D::new([1., 1.], std::f32::consts::PI, [0.5, 0.5]);
        let black = Rgba8::new(0, 0, 0, 255);
        let white = Rgba8::new(255, 255, 255, 255);
        let rect = Visual::rect([1., 1.], black);
        let circle = Visual::circle(1., white);

        let n = 100;
        for _ in 0..n {
            scene.spawn(transform, Some(rect.clone()));
        }

        for entity in scene.entities_mut() {
            entity.transform = other_transform;
            entity.visual = Some(circle.clone());
        }

        for entity in scene.entities() {
            assert_eq!(entity.transform, other_transform);
            assert_eq!(entity.visual, Some(circle.clone()));
        }
    }

    #[test]
    fn defaults() {
        let scene = Scene::default();
        let transform = Transform2D::default();

        assert_eq!(scene.next_id, EntityId::new(0));
        assert!(scene.entities().is_empty());

        assert_eq!(transform, Transform2D::new([0., 0.], 0., [1., 1.]));
    }

    #[test]
    fn serialization() {
        let mut scene = Scene::new();
        let transform = Transform2D::default();
        let other_transform = Transform2D::new([0., 0.], std::f32::consts::PI, [0.5, 0.5]);
        let black = Rgba8::new(0, 0, 0, 255);
        let white = Rgba8::new(255, 255, 255, 255);
        let rect = Visual::rect([1., 1.], black);
        let circle = Visual::circle(1., white);

        let n = 50;
        for _ in 0..n {
            scene.spawn(transform, Some(rect.clone()));
        }
        for _ in 0..n {
            scene.spawn(other_transform, Some(circle.clone()));
        }

        let ron_str = ron::to_string(&scene).expect("Failed to serialize scene");
        let ron_obj: Scene = ron::from_str(&ron_str).expect("Failed to deserialize scene");

        assert_eq!(ron_obj, scene);
    }
}

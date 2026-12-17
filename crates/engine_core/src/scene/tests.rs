use super::*;
use crate::color::Rgba8;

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

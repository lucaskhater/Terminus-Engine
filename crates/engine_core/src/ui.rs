//! On-screen interface elements: menus, buttons, health bars and other HUD parts.
//!
//! UI lives in screen space, separate from any scene: y-down from the
//! window's top-left corner, measured in logical pixels.
//!
//! The current types predate that design and are being rewritten
//! (anchored layout, an element tree).

use crate::color::Rgba8;
use serde::{Deserialize, Serialize};

// UiId

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiId(u64);

impl UiId {
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    pub const fn as_u64(&self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for UiId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

// UiTransform

#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiTransform {
    pub translation: [f32; 2],
    pub rotation: f32,
    pub scale: [f32; 2],
}

impl UiTransform {
    pub const fn new(translation: [f32; 2], rotation: f32, scale: [f32; 2]) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }
}

impl Default for UiTransform {
    fn default() -> Self {
        Self {
            translation: [0.0, 0.0],
            rotation: 0.0,
            scale: [1.0, 1.0],
        }
    }
}

// UiVisual

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UiVisual {
    Rect { shape: [f32; 2], color: Rgba8 },
    Circle { radius: f32, color: Rgba8 },
    Sprite { texture: String, size: [f32; 2] },
    Text { text: String },
}

impl UiVisual {
    pub const fn rect(shape: [f32; 2], color: Rgba8) -> Self {
        Self::Rect { shape, color }
    }

    pub const fn circle(radius: f32, color: Rgba8) -> Self {
        Self::Circle { radius, color }
    }

    pub fn sprite(texture: String, size: [f32; 2]) -> Self {
        Self::Sprite { texture, size }
    }

    pub fn text(text: String) -> Self {
        Self::Text { text }
    }
}

// UiElement

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiElement {
    id: UiId,
    pub transform: UiTransform,
    pub visual: Option<UiVisual>,
    pub hidden: bool,
}

impl UiElement {
    pub(crate) fn new(
        id: UiId,
        transform: UiTransform,
        visual: Option<UiVisual>,
        hidden: bool,
    ) -> Self {
        Self {
            id,
            transform,
            visual,
            hidden,
        }
    }

    pub const fn id(&self) -> UiId {
        self.id
    }
}

// Layer

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    elements: Vec<UiElement>,
    next_id: UiId,
}

impl Layer {
    pub fn new() -> Self {
        Self {
            elements: Vec::new(),
            next_id: UiId::new(0),
        }
    }

    pub fn spawn(&mut self, transform: UiTransform, visual: Option<UiVisual>) -> UiId {
        let id = self.next_id;
        let entity = UiElement::new(id, transform, visual, false);
        self.elements.push(entity);
        self.next_id = UiId::new(self.next_id.as_u64() + 1);
        id
    }

    pub fn element(&self, id: UiId) -> Option<&UiElement> {
        self.elements.iter().find(|e| e.id == id)
    }

    pub fn element_mut(&mut self, id: UiId) -> Option<&mut UiElement> {
        self.elements.iter_mut().find(|e| e.id == id)
    }

    pub fn elements(&self) -> &[UiElement] {
        &self.elements
    }

    pub fn elements_mut(&mut self) -> &mut [UiElement] {
        &mut self.elements
    }
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            elements: Vec::new(),
            next_id: UiId::new(0),
        }
    }
}

// Unit Tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seq_id_gen() {
        let mut layer = Layer::new();
        let transform = UiTransform::new([0., 0.], 0., [1., 1.]);
        let black = Rgba8::new(0, 0, 0, 255);
        let rect = UiVisual::rect([1., 1.], black);

        let n = 100;
        for i in 0..n {
            let id = layer.spawn(transform, Some(rect.clone()));
            assert_eq!(id, UiId::new(i));
        }

        assert_eq!(layer.elements().len(), n as usize);
    }

    #[test]
    fn lookup_hits() {
        let mut layer = Layer::new();
        let transform = UiTransform::new([0., 0.], 0., [1., 1.]);
        let black = Rgba8::new(0, 0, 0, 255);
        let rect = UiVisual::rect([1., 1.], black);

        let n = 100;
        for _ in 0..n {
            layer.spawn(transform, Some(rect.clone()));
        }

        for i in 0..n {
            let element = layer.element(UiId::new(i));
            assert!(element.is_some());
            assert_eq!(element.unwrap().id(), UiId::new(i));
        }

        for i in 0..n {
            let element = layer.element_mut(UiId::new(i));
            assert!(element.is_some());
            assert_eq!(element.unwrap().id(), UiId::new(i));
        }
    }

    #[test]
    fn lookup_misses() {
        let mut layer = Layer::new();
        let mut empty = Layer::new();
        let transform = UiTransform::new([0., 0.], 0., [1., 1.]);
        let black = Rgba8::new(0, 0, 0, 255);
        let rect = UiVisual::rect([1., 1.], black);

        let n = 100;
        let m = 50;
        for _ in 0..m {
            layer.spawn(transform, Some(rect.clone()));
        }

        for i in m..n {
            let element = layer.element(UiId::new(i));
            assert!(element.is_none());
            let entity = layer.element_mut(UiId::new(i));
            assert!(entity.is_none());
        }

        for i in 0..n {
            let element = empty.element(UiId::new(i));
            assert!(element.is_none());
            let entity = empty.element_mut(UiId::new(i));
            assert!(entity.is_none());
        }
    }

    #[test]
    fn lookup_mutability() {
        let mut layer = Layer::new();
        let transform = UiTransform::new([0., 0.], 0., [1., 1.]);
        let other_transform = UiTransform::new([1., 1.], std::f32::consts::PI, [0.5, 0.5]);
        let black = Rgba8::new(0, 0, 0, 255);
        let white = Rgba8::new(255, 255, 255, 255);
        let rect = UiVisual::rect([1., 1.], black);
        let circle = UiVisual::circle(1., white);

        let n = 100;
        for _ in 0..n {
            layer.spawn(transform, Some(rect.clone()));
        }

        for i in 0..n {
            if let Some(element) = layer.element_mut(UiId::new(i)) {
                element.transform = other_transform;
                element.visual = Some(circle.clone());
            } else {
                panic!("Expected Some(&mut UiElement) for UiId({i}), got None.");
            }
        }

        let elements = layer.elements();
        for element in elements {
            assert_eq!(element.transform, other_transform);
            assert_eq!(element.visual, Some(circle.clone()));
        }
    }

    #[test]
    fn bulk_mutability() {
        let mut layer = Layer::new();
        let transform = UiTransform::new([0., 0.], 0., [1., 1.]);
        let other_transform = UiTransform::new([1., 1.], std::f32::consts::PI, [0.5, 0.5]);
        let info = UiVisual::text("Some info".to_string());
        let other_info = UiVisual::text("Some other info".to_string());

        let n = 100;
        for _ in 0..n {
            layer.spawn(transform, Some(info.clone()));
        }

        for element in layer.elements_mut() {
            element.transform = other_transform;
            element.visual = Some(other_info.clone());
        }

        for element in layer.elements() {
            assert_eq!(element.transform, other_transform);
            assert_eq!(element.visual, Some(other_info.clone()));
        }
    }

    #[test]
    fn defaults() {
        let layer = Layer::default();
        let transform = UiTransform::default();

        assert_eq!(layer.next_id, UiId::new(0));
        assert!(layer.elements().is_empty());

        assert_eq!(transform, UiTransform::new([0., 0.], 0., [1., 1.]));
    }

    #[test]
    fn serialization() {
        let mut layer = Layer::new();
        let transform = UiTransform::default();
        let other_transform = UiTransform::new([0., 0.], std::f32::consts::PI, [0.5, 0.5]);
        let sprite = UiVisual::sprite("./path/to/some/asset".to_string(), [16., 16.]);
        let text = UiVisual::text("Some text".to_string());

        let n = 50;
        for _ in 0..n {
            layer.spawn(transform, Some(sprite.clone()));
        }
        for _ in 0..n {
            layer.spawn(other_transform, Some(text.clone()));
        }

        let ron_str = ron::to_string(&layer).expect("Failed to serialize UI layer");
        let ron_obj: Layer = ron::from_str(&ron_str).expect("Failed to deserialize UI layer");

        assert_eq!(ron_obj, layer);
    }
}

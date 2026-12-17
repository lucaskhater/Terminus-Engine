//! Colours shared by scenes and UI.
//!
//! Colours are stored as 8-bit sRGB values, the encoding colour pickers and
//! image editors use, with straight (not premultiplied) alpha. A renderer must
//! convert them to linear colour before blending.

use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba8(u8, u8, u8, u8);

impl Rgba8 {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self(r, g, b, a)
    }

    pub const fn r(&self) -> u8 {
        self.0
    }

    pub const fn g(&self) -> u8 {
        self.1
    }

    pub const fn b(&self) -> u8 {
        self.2
    }

    pub const fn a(&self) -> u8 {
        self.3
    }

    // Implement later
    //
    // hex getter
    // constructor from hex
}

impl std::fmt::Display for Rgba8 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({0}, {1}, {2}, {3})", self.0, self.1, self.2, self.3)
    }
}

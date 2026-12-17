//! Terminus Engine core: the data of a game, with no window, graphics or audio.
//!
//! Everything a game *is* lives here as plain data: [`scene`]s and the
//! entities in them, UI layers, and the colours they use. Other crates read
//! this data to draw a frame, play sounds or run an editor. This crate never
//! depends on them.
//!
//! Because nothing here touches the operating system, all of it can be tested
//! and simulated without opening a window.
//!
//! # Modules
//!
//! - [`scene`]: the places in a game and the entities in them.
//! - [`ui`]: on-screen interface elements such as menus and HUDs.
//! - [`color`]: colours shared by scenes and UI.

pub mod color;
pub mod scene;
pub mod ui;

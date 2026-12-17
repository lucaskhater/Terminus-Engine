# Terminus Engine

[![Terminus Engine GitHub Actions](https://github.com/lucaskhater/Terminus-Engine/actions/workflows/ci.yml/badge.svg)](https://github.com/lucaskhater/Terminus-Engine/actions/workflows/ci.yml)

A small, data-driven 2D game engine in Rust, built from scratch to learn the design and architecture of game engines.

> **Status:** learning project, early development. Not ready for making games yet.

## Why this project

As someone who is passionate about both games and technology I have always been curious about how games work under the hood. This project was born of the desire to learn how game engines function, as well as the decision to learn an approach other than OOP, which I have used a lot in engineering school, opting for data-oriented design. This avoids the ownership and responsibility questions from OOP, which don't always have straightforward answers in game engine development.

I decided to use Rust due to its memory and thread safety without the runtime overhead of a garbage collector, which seems to me very appealing for game engine design.

## Core ideas

- **One source of truth.** The game's state is plain data (scenes and their entities), independent of any output.
- **Simulation without graphics.** A scene can run as pure data: no window, GPU or audio needed.
- **Outputs only read.** Rendering and audio read the data to produce output; they never change it.
- **Data over objects.** Entities hold data, not behaviour. Behaviour lives in systems that read and update the scene.

## Project layout

| Path | What it holds |
| --- | --- |
| `crates/engine_core` | Scene and UI data, serialization. No window, graphics or OS code. |
| `docs/decisions.md` | Design decisions: context, options, the choice made and why. |

## Building and testing

Requires Rust 1.85 or newer (edition 2024).

```sh
cargo build
cargo test
cargo doc --open   # browse the API documentation
```

## Roadmap

- [ ] Phase 1: serializable scene data and core types
- [ ] Phase 2: simulation loop, commands and events
- [ ] Phase 3: window and `wgpu` renderer
- [ ] Phase 4: code-only sample game
- [ ] Phase 5: scene files and project manifests
- [ ] Phase 6: editor
- [ ] Phase 7: platform-specific UI and build tooling

## Conventions

- World space is y-up, in world units; angles are radians, counter-clockwise positive.
- UI space is y-down from the window's top-left corner, in logical pixels.
- Colours are 8-bit sRGB with straight alpha.
- Scene files use [RON](https://github.com/ron-rs/ron).

See [docs/decisions.md](docs/decisions.md) for reasoning.

## Learning resources

### Planned

- *Game Programming Patterns*, Robert Nystrom
- "Fix Your Timestep!", Glenn Fiedler
- *Learn Wgpu*

## License

MIT. See [LICENSE](LICENSE).

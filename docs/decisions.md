## [D-001] Refactor existing phase 1 code rather than start over (2026-12-16) [Accepted]
### Context
Decided to study more about game development in Rust. Want to avoid OOP patterns to explore
other avenues for game/game engine development that can avoid conflicts of ownership and
simulations that depend on update order.

- Code was ~300 lines;
- Structs already held data only, no tie between behaviors and entities;
- Review found specific gaps: no validation, no despawn, ui.rs copied from scene.rs.
### Options
- Considered patching existing code to have a complete, robust base to work from;
- Also considered starting from scratch to have a blank slate to work from with new knowledge.
### Decision
Decided to patch the existing code because the structs already held only data. Freedom to avoid
rewriting similar code (frustration/burnout) and to learn how to make changes to an existing
codebase in a methodical, well-planned manner.
### Consequences
Might take more time to reach phase 2 than expected. The trade-off is worth it (no deadline, will
learn a valuable skill mentioned above).
- v0-plain-structs created as a comparison point;
- ui.rs gets rewritten, not much of value that differs from scene.rs.

## [D-002] Implement GitHub Actions on push (2026-12-16) [Accepted]
### Context
Crate lost its edition setting during the workspace refactor, and the tests broke in a way that was hard
to diagnose.

- Only 14 unit tests;
- Code was ~300 lines;
- Linter (clippy) is fast.
### Options
- Considered keeping the same workflow as previous (perform tests and linter before commit & push)
  which is platform independent, as well as simple and familiar;
- Also considered implementing github actions, which required learning how they work and are github
  specific, but make buggy code easier to detect on remote and later can test for other platforms.
### Decision
Decided to learn and implement github actions. They were simple to implement and allow the following to
be guaranteed on every push:
- Format;
- Run tests;
- Run clippy.
### Consequences
- Implemented .github/workflows/ci.yml;
- Will have to review when I start using branches and pull request;
- Toolchain is set explicitly (dtolnay/rust-toolchain@stable), doesn't depend on runner's environment.

## [D-003] World Axes: Y up, X right | UI Axes Y down, X right (2026-12-16) [Accepted]
### Context
3D is planned after 2D; scene files will exist before then; changing the world's direction later means
migrating every file.
### Options
- World y-up, UI y-down: Two directions to keep in mind, one per space;
- Y-up for both: UI and input awkward all the time;
- y-down for both: In 3D, y-down is effectively unheard of.
### Decision
World y-up with counter-clockwise-positive radians; UI y-down from the window's top-left.
### Consequences
- Mouse-to-world conversion (Phase 3) includes a y flip inside the camera;
- UI anchor (0,0) is the top-left;
- 2D world becomes the XY plane in 3D.

## [D-004] Units, transform order, colour encoding and shape placement (2026-12-16) [Accepted]
### Context
The Phase 3 renderer, the editor and anyone writing scene files by hand must agree on what the numbers in a
scene mean. A convention nobody writes down gets decided by accident in whichever code is written first.
### Options
- Units: abstract world units mapped to the screen by a camera, or pixels. Pixels tie game data to the window
  size and screen density.
- Transform order: scale, then rotate, then translate (scaling happens along the entity's own axes), or another
  order (scaling after rotation stretches along the world axes instead).
- Colour: 8-bit sRGB with straight alpha (what colour pickers produce; compact and readable in files), or linear
  floats (what shaders blend in; unintuitive to write by hand).
- Shape placement: centred on the entity's local origin, or with a corner at the origin.
- Rectangle sizes: full width and height, or half-sizes (half-extents, common in physics code).
### Decision
- World in world units, mapped by a camera; UI in logical pixels.
- Scale, then rotate, then translate, all around the entity's local origin.
- `Rgba8` is sRGB-encoded with straight alpha.
- Every visual is centred on the local origin; rectangle sizes are full width and height.
- The default transform is the identity, exposed as `Transform2D::IDENTITY`.
### Consequences
- The renderer must convert sRGB to linear colour before blending.
- The camera owns the world-to-screen mapping, including the y flip from D-003.
- Code that uses half-extents (physics, later) must convert explicitly.

## [D-005] Maths types: own Vec2 now, glam when 3D starts (2026-12-16) [Accepted]
### Context
`[f32; 2]` has no arithmetic, so vector maths is written by hand with `[0]` and `[1]`. 3D is planned, and
learning how the maths works is a goal of the project.
### Options
- Keep arrays: no work now, but no operators and easy mistakes.
- Write my own `Vec2`: a small exercise that teaches operator overloading and the rotation convention.
- Use `glam` with its `serde` feature: well documented and used across the wgpu ecosystem, but less learning.
### Decision
Write my own `Vec2` for 2D. Switch to `glam` when 3D starts, recorded as a new entry that supersedes this one.
### Consequences
- `Vec2` replaces `[f32; 2]` in `Transform2D` and `Visual`. This happens before `format_version` exists, so
  no file migration is needed.
- Tests must check the conventions directly (e.g. rotating (1, 0) by 90° gives (0, 1)).
- When switching to `glam`, check that scene files are written the same way, or bump `format_version`.

## [D-006] Versioning: edition, crate version and file format version (2026-12-16) [Accepted]
### Context
Three different version numbers exist and are easy to confuse: the Rust edition, the crate version and the
scene file format version.
### Options
- Versions per crate, or shared across the workspace.
- Edition: 2024 is the latest stable edition.
### Decision
- `edition = "2024"` and `rust-version = "1.85"` (the first compiler that supports it), shared through
  `[workspace.package]`.
- Engine crates share one version. While the API is unstable it stays at `0.x`: the minor version goes up,
  with a git tag, at the end of each phase (`0.2.0` after Phase 1); the patch version is for fixes.
- `format_version` is independent: it goes up only when an older file would no longer load correctly.
### Consequences
- Engine crates move in lockstep; apps such as `sample_game` keep their own versions.
- Edition upgrades happen between phases, with `cargo fix --edition`, in their own commit.

## [D-007] Module layout (2026-12-17) [Accepted]
### Context
`scene.rs` held five types and about 170 lines of tests. In Rust, privacy is per module, so the file layout
decides which code can see which private fields.
### Options
- One file per module, one file per type, or grouping by shared rules.
- `scene/mod.rs` (older style) or `scene.rs` next to a `scene/` folder (style recommended since Rust 2018).
- Public submodules (`pub mod transform`) or private submodules with re-exports (`pub use`).
### Decision
- `scene.rs` next to a `scene/` folder; no `mod.rs` files.
- `Scene`, `Entity` and `EntityId` stay in `scene.rs`: they protect the ID rules together, and keeping them in
  one module lets privacy enforce those rules.
- `Transform2D` and `Visual` live in private submodules and are re-exported from `scene`.
- Unit tests live in `scene/tests.rs`; integration tests (public API only) will go in the crate's `tests/` folder.
- Modules only depend "downwards": `color` (and later `math`) depend on nothing; `scene` and `ui` depend on
  those but never on each other; `world` (Step 5) depends on both.
### Consequences
- Public paths (`engine_core::scene::Transform2D`) don't depend on which file a type is in.
- `Entity::new` can become fully private instead of `pub(crate)`, so only the scene module can create entities.
- Doc links in submodules must name the parent's items through `super::`, e.g. `` [`Entity`](super::Entity) ``.

## [D-008] Entity IDs are never reused (2026-12-17) [Proposed]
### Context
Step 3 adds despawning. Entity IDs appear in saved files and will be used to refer from one entity to another.
### Options
- A `u64` counter that only goes up: IDs are stable across save and load, and a stale ID safely finds nothing;
  lookup is a search rather than direct indexing.
- Generational indices (as in the `slotmap` crate): direct indexing, reused slots detected by a generation
  number; IDs are less meaningful in saved files.
### Decision
Proposed: keep the counter that only goes up. To be confirmed when implementing Step 3.
### Consequences
- `next_id` is saved in scene files so IDs are never reused, even after a load.
- Entities stay sorted by ID, so lookup can use binary search (O(log n)).
- Revisit only if a profiler shows lookup is a real cost.

## [D-009] Documentation conventions (2026-12-17) [Accepted]
### Context
The project is for learning, so the docs should teach the concepts, not only label the types. Docs that drift
away from the code are worse than none.
### Options
- Docs written next to the code, or in separate Markdown files pulled in with `include_str!`.
- Short item docs plus longer module docs, or long docs on every item.
### Decision
- Item docs stay next to the code and short: meaning, units, edge cases.
- Concepts and conventions are explained once, in module docs (`//!`).
- Defaults are named constants (e.g. `IDENTITY`), documented in one place.
- Examples in docs are tests and must pass.
- `include_str!` only for the README, as the crate's front page.
- Docs describe the code as it is; plans go in this file.
### Consequences
- Folding comments in the editor keeps the code readable while editing.
- A doc example breaks the build when the API changes, which keeps it accurate.

## [D-010] How 2D and 3D coexist (2026-12-17) [Open]
### Context
3D is planned after 2D. The choice affects the transform and visual types, but not the scene machinery
(IDs, validation, saving, the editor), which is the same for both.
### Options
- Separate 2D and 3D types (as Godot does): two parallel sets of types and systems.
- One 3D transform for everything, 2D being z = 0 (as Bevy does): 2D carries unused data.
- One scene whose entities carry either 2D or 3D data, as an enum or as separate component types.
### Decision
Not decided yet. Revisit when starting 3D, or when component storage arrives.
### Consequences
- D-003 (y-up world) keeps all three options open: a `Transform2D` converts to 3D without loss
  (translation (x, y, 0), rotation around Z, scale (x, y, 1)).

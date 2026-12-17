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

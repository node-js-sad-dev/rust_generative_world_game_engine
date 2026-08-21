# Project structure refactor

## Outcome

The repository now follows a conventional Rust package layout: a small binary entry point in `src/main.rs`, reusable application code in `src/lib.rs`, feature-oriented modules under `src/`, and non-application learning exercises outside the compiled crate.

```text
rust_learn/
├── Cargo.toml
├── exercises/
│   └── ts_utils_practice.rs
├── feedback/
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── math.rs
│   ├── cli/
│   │   ├── mod.rs
│   │   ├── args.rs
│   │   └── stats.rs
│   └── world/
│       ├── mod.rs
│       ├── block.rs
│       ├── chunk.rs
│       └── player.rs
└── test_data/
    └── test_data.txt
```

## What changed

### 1. Added a library crate root

[`src/lib.rs`](../src/lib.rs) declares the reusable parts of the package:

```rust
pub mod cli;
pub mod math;
pub mod world;
```

A Cargo package can contain both:

- a **library target**, rooted at `src/lib.rs`;
- a **binary target**, rooted at `src/main.rs`.

This is a common layout even when there is only one executable. The library contains behavior that can later be imported by integration tests, examples, benchmarks, or another binary. The binary remains responsible only for process-level work such as collecting arguments, printing the final error, and choosing an exit status.

### 2. Reduced `main.rs` to an entry point

[`src/main.rs`](../src/main.rs) now imports the package library by its crate name and calls `cli::run`.

It no longer declares the complete module tree. This avoids compiling the same source separately as part of both the binary and library and gives the application one clear module root.

Inside `lib.rs`, `crate::...` means “start at this library crate’s root.” Inside `main.rs`, `rust_learn::...` refers to the package’s library target.

### 3. Moved CLI code out of `src/test`

The CLI is production code, so it now lives under [`src/cli`](../src/cli/mod.rs):

- `mod.rs` coordinates the CLI workflow and exposes the public `run` function;
- `args.rs` parses and validates arguments;
- `stats.rs` computes and prints the summary.

The `args` and `stats` modules are private because callers only need the higher-level `cli::run` API. This keeps implementation details from becoming accidental public APIs.

The name `test` has a specific meaning in Rust projects. Normal test locations are:

- `#[cfg(test)] mod tests` beside the code for private unit tests;
- files under top-level `tests/` for integration tests that use the public library API.

Production code should therefore not live under a module named `test`.

### 4. Grouped the world model by domain concept

The old hierarchy used paths such as:

```text
world/block/entity.rs
world/chunk/entity.rs
world/player/entity.rs
```

That resembles frameworks where every domain object is called an entity, but it is not especially descriptive in a small Rust project. The new files state what they contain:

- [`world/block.rs`](../src/world/block.rs): `Block` and `BlockType`;
- [`world/chunk.rs`](../src/world/chunk.rs): `Chunk` and `ChunkCoord`;
- [`world/player.rs`](../src/world/player.rs): `Player` and `PlayerState`;
- [`world/mod.rs`](../src/world/mod.rs): `World` and the module’s public exports.

`world/mod.rs` keeps its child modules private and re-exports their important types:

```rust
pub use block::{Block, BlockType};
pub use chunk::{Chunk, ChunkCoord};
pub use player::{Player, PlayerState};
```

Other modules can therefore write:

```rust
use crate::world::{Block, Chunk, World};
```

instead of depending on internal paths such as `crate::world::block::entity::Block`. This is a small example of designing a clean module API.

### 5. Simplified the utility module

The project had a directory containing only `utils/math.rs`. A nested `utils` namespace adds little information when there is only one focused math module, so it became [`src/math.rs`](../src/math.rs).

Broad names such as `utils`, `helpers`, and `common` often grow into unrelated collections. Prefer a name that describes the responsibility, such as `math`, `parsing`, `coordinates`, or `storage`.

If math later grows into several files, it can become a directory again:

```text
src/math/
├── mod.rs
├── vector.rs
└── matrix.rs
```

### 6. Moved practice code outside the application crate

The TypeScript-to-Rust worksheet moved to [`exercises/ts_utils_practice.rs`](../exercises/ts_utils_practice.rs).

It is valuable learning material, but it is not part of the CLI or world model. Keeping it under `src/` made Cargo compile it with the application, which produced many dead-code warnings. Moving it to `exercises/` preserves the work without treating it as production code.

This `exercises/` directory is a repository convention, not a special Cargo directory. If an exercise should become runnable, give it a `main` function and place it under Cargo’s special `examples/` directory. If it becomes a test, move the relevant assertions into a unit-test module or top-level `tests/` file.

## Why some directories still use `mod.rs`

Rust supports both of these equivalent module layouts:

```text
src/cli.rs
src/cli/args.rs
```

and:

```text
src/cli/mod.rs
src/cli/args.rs
```

This project uses `mod.rs` for `cli` and `world` because each module has meaningful code of its own as well as child modules. Both styles are normal; consistency and clarity matter more than choosing one universally.

## Where future code should go

Use this rule of thumb:

| New code | Suggested location |
|---|---|
| CLI argument or output behavior | `src/cli/` |
| Blocks, chunks, players, world storage | `src/world/` |
| Vector/matrix helpers | `src/math.rs`, later `src/math/` |
| Unit tests for a module | `#[cfg(test)] mod tests` in that module |
| End-to-end public API tests | top-level `tests/` |
| Runnable demonstrations | top-level `examples/` |
| Benchmarks | top-level `benches/` |
| Notes and incomplete exercises | top-level `exercises/` |

Avoid creating a new directory for every struct. Start with one file per cohesive concept, and split it only when the file contains multiple responsibilities or becomes difficult to navigate.

## Small API improvements made during the move

- `cli_tool` was renamed to `cli::run`, which reads naturally at the call site.
- `CliToolPayload` became the private `CliOptions`; it represents parsed configuration, not a transport payload.
- `world_stats` became the private `print_world_stats`, making its output side effect explicit.
- `print_world_stats` now borrows the file path as `&str` instead of taking ownership of a `String` it only reads.
- `Player` gained a constructor and state accessors, giving its private state field a usable public API.
- Related block matching arms were combined without changing their behavior.

## Verification

After the refactor:

- `cargo fmt --check` passes;
- `cargo check` passes without warnings;
- `cargo test` passes;
- `cargo clippy -- -D warnings` passes;
- the valid map CLI still prints the same summary and exits with status 0;
- invalid options and unreadable files still print controlled errors and exit with status 1.

The refactor changes organization and module boundaries, not the CLI’s user-visible behavior.

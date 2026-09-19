# Project Context

> Current project memory is `Project Memory.md` in the vault configured by
> `OBSIDIAN_VAULT_PATH` in the ignored `.env.local` file.
> Read and maintain it as directed by `AGENTS.md`. This document retains historical
> background and PDF summaries; some implementation details below are outdated.

Last reviewed: 2026-08-20

This document is a durable reference for future questions and tasks about this repository. It summarizes the current Rust code and the three project PDFs. When the implementation changes materially, review and update this file.

## Project Goal

This is a learning-oriented Rust project for a TypeScript backend developer working toward a simple Minecraft-like voxel engine. The intended progression is:

1. Rust fundamentals and ownership.
2. Math, windowing, and a small 2D engine.
3. A low-level 3D renderer.
4. Procedural voxel chunks and meshing.
5. Collision, interaction, profiling, and cleanup.

The current implementation has completed Weeks 1-2 of the study plan: syntax, ownership and borrowing exercises, structs, enums, modules, collections, error handling, and a small text-map CLI. Some initial voxel-world data types also exist.

## Repository Map

```text
Cargo.toml
src/
  main.rs                         Small binary entry point
  lib.rs                          Library crate root
  math.rs                         Small vector helper
  cli/
    mod.rs                        CLI orchestration and map loading
    args.rs                       Command-line argument parser
    stats.rs                      World statistics output
  world/
    mod.rs                        World and public domain re-exports
    block.rs                      BlockType, Block behavior, and parsing
    chunk.rs                      Chunk storage and chunk index conversion
    local_block_pos.rs            LocalBlockPos and world position conversion
    player.rs                     Player and PlayerState
exercises/
  ts_utils_practice.rs            Early TS-to-Rust learning worksheet
```

The package has both a library target (`src/lib.rs`) and a binary target (`src/main.rs`). There are currently no actual `#[test]` functions or top-level integration tests.

## Build Configuration

- Package: `rust_learn`
- Version: `0.1.0`
- Rust edition: 2024
- External dependencies: none

## Runtime Flow

`main.rs` collects command-line arguments and passes them to `rust_learn::cli::run`.

The intended map mode flow is:

```text
--map <path> or --map=<path>
    -> parse_args
    -> parse_options
    -> handle_file
    -> parse rectangular character map
    -> group Blocks into 10x10 Chunks
    -> construct World
    -> print_world_stats
```

## World Model

### BlockType

`BlockType` contains:

- `Air`
- `Dirt`
- `Grass`
- `Stone`
- `Water`
- `Sand`

It derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, and `Hash`.

### Block

A `Block` contains:

- `block_type: BlockType`
- `local_pos: LocalBlockPos`

Its methods provide:

- Solidity classification.
- Display-character conversion.
- Hardness values.
- Parsing from names.
- Parsing from map characters.

Map character encoding:

| Character | Block type | Solid | Hardness |
|-----------|------------|------:|---------:|
| space     | Air        |    no |        0 |
| `D`       | Dirt       |   yes |        1 |
| `G`       | Grass      |   yes |        1 |
| `S`       | Stone      |   yes |        3 |
| `W`       | Water      |    no |        0 |
| `A`       | Sand       |   yes |        1 |

### LocalBlockPos

`BlockCoords` represents a block position inside a chunk. `Chunk.chunk_pos` stores the chunk's X/Y/Z position in the world chunk grid.

It supports:

- Construction from X/Y/Z integers.
- Producing a neighboring coordinate.
- Multiplying coordinates by chunk size through `origin_block`.
- Converting a world position to a chunk-local position with Euclidean remainder.

World/chunk conversions support all three axes, including negative Z coordinates.

### Chunk

A `Chunk` contains:

- `chunk_size: i32`
- `blocks: Vec<Block>`
- `chunk_pos: [i32; 3]`

`Chunk::chunk_indexes` converts a floating-point world position into three-dimensional chunk indexes using division followed by `floor`. This correctly distinguishes negative chunks.

Chunk block storage is currently a simple vector, not a fixed-size dense array or a coordinate-to-index representation.

### World

A `World` contains:

- `chunk_size`
- `players: Vec<Player>`
- `chunks: Vec<Chunk>`

`chunk_by_world_coord` searches linearly for a matching chunk and creates an empty chunk if it does not exist. `init_world_from_file` is a placeholder returning an empty world with chunk size 2.

### PlayerState

`PlayerState` stores:

- `position: [f32; 3]`
- `velocity: [f32; 3]`
- `yaw`
- `pitch`

It supports movement by a delta, setting velocity, applying velocity using delta time, and setting view angles. `add_vec3` mutates one three-element array by adding another.

`Player` currently only wraps a private `PlayerState` and has no constructor or behavior.

## 3D Coordinates

Chunk positions and chunk indexes use [i32; 3]. LocalBlockPos conversions, chunk lookup, seeded generation, and statistics include Z. TerrainSource::sample accepts X/Y/Z; sample_row accepts Y, Z, start X, and width. Block::get_height accepts a seed and [f64; 3] sample position.

Seed generation uses 10 chunks per axis with 10 blocks per chunk axis (one million blocks). Text maps remain a single Z=0 layer. The temporary CLI run function currently prints a noise sample instead of dispatching map/seed modes.

## CLI Behavior

`parse_args` accepts these forms:

```text
--map path/to/map.txt
--map=path/to/map.txt
```

Map loading:

- Reads the whole file as text.
- Requires at least one line.
- Requires every row to contain the same number of characters.
- Converts every character into a block.
- Uses a hard-coded chunk size of 10.
- Groups blocks by `(chunk_x, chunk_y)` in a `HashMap`.
- Sorts the resulting chunks by X and then Y.
- Creates a world with no players.

Statistics include:

- Input mode and source value.
- Width, height, and depth derived from occupied block coordinates.
- Number of chunks.
- Total cells.
- Count of every block type.
- Solid and non-solid totals.
- Most common block type.

If multiple types tie for most common, the selected type is not guaranteed because the maximum is chosen by iterating a `HashMap`.

## Rust Practice Exercises

`exercises/ts_utils_practice.rs` is intentionally outside the compiled application crate. It contains private learning exercises and alternative implementations for:

- Clamping integers.
- Testing even numbers.
- Extracting initials.
- Slugifying text.
- Counting words.
- Sum and average calculations.
- Selecting a player with the highest score.
- Parsing ports into `u16`.
- Formatting byte sizes.
- Consuming versus borrowing a `String`.
- Counting words without cloning.
- Building a borrowed word vector and an owned-key frequency map.
- Basic explicit lifetime syntax.

This module directly reflects the early exercises in the study-plan PDF.

## Current Known Issues

1. There are no automated tests yet; the study plan introduces them in Week 3.
2. Text map input represents one layer at Z=0; the world model supports all three axes.
3. Chunk lookup is a linear scan over `Vec<Chunk>`, which is acceptable for learning but not scalable.
4. `LocalBlockPos::origin_block` may have confused semantics because the type otherwise represents a chunk-local coordinate.
5. Some comments in the preserved exercise worksheet display mojibake caused by an earlier encoding mismatch.
6. The “most common block” result is nondeterministic when multiple block types have equal counts.

## PDF Notes

### `rust_ownership_borrowing_cheatsheet.pdf`

A detailed 10-page ownership reference for TypeScript developers. Its central model is:

- Every value has an owner responsible for cleanup.
- Non-`Copy` values such as `String` and `Vec<T>` normally move.
- Small `Copy` values such as integers remain usable after assignment.
- `&T` gives temporary shared read access.
- `&mut T` gives temporary exclusive mutable access.
- At a given time, data can have many shared readers or one mutable writer, but not both.
- `*reference` accesses the referenced value, although method calls often auto-dereference.
- Clone only when a genuinely independent owned value is needed.
- Lifetimes describe and verify relationships; annotations do not extend how long values live.

Suggested function API defaults:

- Read text with `&str`.
- Read collections with `&[T]`.
- Mutate caller-owned data with `&mut T`.
- Take `T` when the function should consume or retain ownership.
- Prefer owned return values when reference lifetimes would make an API needlessly complex.

### `Rust_Ownership_Borrowing_Cheatsheet_TS.pdf`

A shorter four-page TypeScript comparison covering:

- Garbage collection versus compile-time ownership.
- Rust moves versus JavaScript object-reference copying.
- Immutable and mutable borrowing.
- Dereferencing.
- `Copy` versus explicit `Clone`.
- Introductory lifetime relationships.

Its compact translation guide is:

```text
TS immutable binding        -> Rust owner binding
TS mutable binding          -> let mut
read an object              -> &T
modify caller-owned object  -> &mut T
deep-copy an object         -> .clone()
```

### `Rust_to_Voxel_Engine_Study_Plan_for_a_TypeScript_Backend_Developer.pdf`

The recommended comprehensive path is 16 weeks at approximately 30-60 minutes per day, six study days per week, with an optional two-week buffer.

Recommended primary stack:

- `winit`: window and input events.
- `wgpu`: low-level cross-platform rendering.
- `nalgebra`: vectors, matrices, and transforms.
- `noise`: procedural terrain.
- `rayon`: later parallel chunk generation and meshing.
- Bevy: optional accelerator and comparison path.
- Rapier: optional physics evaluation after manual collision basics.

The plan advises avoiding `cgmath` for new work and postponing Rayon, Rapier, and greedy meshing until the sequential world model is correct.

## Sixteen-Week Roadmap

| Week | Focus | Intended milestone |
|---:|---|---|
| 1 | Rust setup, ownership, borrowing | Small Rust exercises |
| 2 | Structs, enums, `Result`, modules | CLI utilities and data models |
| 3 | Traits, iterators, collections, tests | Unit-tested utility crate |
| 4 | Light lifetimes/concurrency, noise CLI | Deterministic terrain CLI |
| 5 | Vectors, matrices, coordinate spaces | Math utilities and transform intuition |
| 6 | `winit`, `wgpu`, basic 2D rendering | Moving rectangle application |
| 7 | ECS and update scheduling | Small 2D ECS sandbox |
| 8 | Camera, tilemap, state loading | Finished 2D micro-engine |
| 9 | 3D spaces, projection, depth, cube | 3D cube viewer |
| 10 | Fly camera, transforms, shaders | Navigable multi-cube scene |
| 11 | Voxel data and noise generation | Deterministic chunk generator |
| 12 | Naive voxel meshing/rendering | First rendered voxel terrain |
| 13 | Hidden-face and chunk-border culling | Faster correct voxel renderer |
| 14 | Greedy meshing and parallel jobs | Remeshing/rebuild queue |
| 15 | Gravity, AABB, raycast interaction | Walkable editable prototype |
| 16 | Benchmarks, profiling, tests, docs | Stable documented voxel demo |

## Intended Architecture

The PDFs recommend a data-first architecture with pure or mostly pure generation, meshing, and collision functions. Rendering should consume prepared mesh buffers rather than own world-generation logic.

```text
Input
  -> Player controller
  -> Player/camera state

Chunk coordinates
  -> Noise terrain generation
  -> Chunk store
  -> Dirty chunk queue
  -> Naive/culling/greedy mesher
  -> GPU-ready mesh buffers
  -> wgpu renderer

World block queries
  -> AABB collision and raycast interaction
```

Recommended implementation order:

1. Correct world and chunk data.
2. Deterministic generation.
3. Naive rendering.
4. Hidden-face culling.
5. Cross-chunk boundary correctness.
6. Greedy meshing.
7. Parallel generation/remeshing.
8. Collision and block interaction.
9. Profiling-driven optimization.

## Useful Reference Names for Future Tasks

Future requests can refer to these labels:

- **current CLI**: argument parsing, text-map loading, chunk grouping, and statistics.
- **current world model**: `World`, `Chunk`, `BlockCoords`, `Block`, and `BlockType`.
- **Rust practice exercises**: `exercises/ts_utils_practice.rs`.
- **ownership cheatsheets**: both ownership/borrowing PDFs.
- **study plan**: the 16-week voxel-engine PDF.
- **Week N**: the corresponding roadmap stage above.
- **known issues**: the numbered issues in this document.
- **intended architecture**: the data-first generation-to-rendering pipeline above.

## Sensible Next Tasks

The closest next steps, based on both the current code and the study plan, are:

1. Finish CLI validation and replace routine panics with useful `Result` errors.
2. Add unit tests for block parsing, argument parsing, chunk indexes, negative coordinates, and vector math.
3. Add integration tests for loading a small rectangular map and producing deterministic statistics.
4. Clarify world-space, chunk-index, and chunk-local coordinate names and types.
5. Implement dense chunk-local indexing such as `(x, y, z) -> usize` before rendering work.
6. Finish the ASCII terrain CLI before introducing graphics dependencies.

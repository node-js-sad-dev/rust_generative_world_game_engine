use super::CliMode;
use crate::world::{Block, BlockType, World};
use std::collections::HashMap;

fn world_dimensions(world: &World) -> (usize, usize) {
    let mut min_x: Option<i32> = None;
    let mut max_x: Option<i32> = None;
    let mut min_y: Option<i32> = None;
    let mut max_y: Option<i32> = None;

    for chunk in &world.chunks {
        for block in &chunk.blocks {
            let world_x = chunk.indexes[0] * world.chunk_size + block.chunk_coord.x;
            let world_y = chunk.indexes[1] * world.chunk_size + block.chunk_coord.y;

            min_x = Some(min_x.map_or(world_x, |current| current.min(world_x)));
            max_x = Some(max_x.map_or(world_x, |current| current.max(world_x)));
            min_y = Some(min_y.map_or(world_y, |current| current.min(world_y)));
            max_y = Some(max_y.map_or(world_y, |current| current.max(world_y)));
        }
    }

    match (min_x, max_x, min_y, max_y) {
        (Some(min_x), Some(max_x), Some(min_y), Some(max_y)) => {
            let width = (max_x - min_x + 1) as usize;
            let height = (max_y - min_y + 1) as usize;

            (width, height)
        }
        _ => (0, 0),
    }
}

pub(super) fn print_world_stats(world: &World, mode: CliMode, value: &str) {
    let (width, height) = world_dimensions(world);
    let total_cells: usize = world.chunks.iter().map(|chunk| chunk.blocks.len()).sum();

    let mut solid_block_count: usize = 0;
    let mut non_solid_block_count: usize = 0;

    let mut block_counts_by_type: HashMap<BlockType, usize> = Block::ALL_BLOCK_TYPES
        .into_iter()
        .map(|block_type| (block_type, 0))
        .collect();

    for chunk in &world.chunks {
        for block in &chunk.blocks {
            if block.is_solid() {
                solid_block_count += 1;
            } else {
                non_solid_block_count += 1;
            }

            *block_counts_by_type.entry(block.block_type).or_insert(0) += 1;
        }
    }

    let most_common_block = block_counts_by_type
        .iter()
        .max_by_key(|(_, count)| *count)
        .map(|(block, _)| block);

    let mut result: Vec<String> = Vec::new();

    result.push(match mode {
        CliMode::Map => format!("Mode: Map\nFile path: {value}"),
        CliMode::Seed => format!("Mode: Seed\nSeed: {value}"),
    });

    result.push(format!("Width: {}", width));
    result.push(format!("Height: {}", height));
    result.push(format!("Total count of chunks: {}", world.chunks.len()));

    result.push(format!("Total cells: {}", total_cells));

    result.push(String::from("Count of blocks by type"));

    for block in Block::ALL_BLOCK_TYPES {
        let count = block_counts_by_type.get(&block).unwrap_or(&0);
        result.push(format!("{:?}: {}", block, count));
    }

    result.push(format!("Solid count: {}", solid_block_count));
    result.push(format!("Non-solid count: {}", non_solid_block_count));

    if let Some(block) = most_common_block {
        result.push(format!("Most common block: {:?}", block));
    }

    println!("{}", result.join("\n"));
}

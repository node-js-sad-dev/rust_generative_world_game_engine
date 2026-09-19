use super::CliMode;
use crate::world::{Block, BlockType, World};
use std::collections::HashMap;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BlockCoords, Chunk};

    #[test]
    fn dimensions_include_depth_across_negative_and_positive_chunks() {
        let mut world = World {
            chunk_size: 10,
            players: vec![],
            chunks: vec![],
        };
        assert_eq!(world_dimensions(&world), [0; 3]);
        for z in [-1, 1] {
            world.chunks.push(Chunk {
                chunk_size: 10,
                chunk_pos: [0, 0, z],
                blocks: vec![Block {
                    block_type: BlockType::Stone,
                    local_pos: BlockCoords::new(0, 0, 3),
                }],
            });
        }
        assert_eq!(world_dimensions(&world), [1, 1, 21]);
    }
}

fn world_dimensions(world: &World) -> [usize; 3] {
    let mut bounds: Option<([i64; 3], [i64; 3])> = None;
    for chunk in &world.chunks {
        for block in &chunk.blocks {
            let pos = block
                .local_pos
                .world_position(chunk.chunk_pos, world.chunk_size);
            let (min, max) = bounds.get_or_insert((pos, pos));
            for axis in 0..3 {
                min[axis] = min[axis].min(pos[axis]);
                max[axis] = max[axis].max(pos[axis]);
            }
        }
    }
    bounds.map_or([0; 3], |(min, max)| {
        std::array::from_fn(|axis| (max[axis] - min[axis] + 1) as usize)
    })
}
pub(super) fn print_world_stats(world: &World, mode: CliMode, value: &str) {
    let [width, height, depth] = world_dimensions(world);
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
    result.push(format!("Depth: {}", depth));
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

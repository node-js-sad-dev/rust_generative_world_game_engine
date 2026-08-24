use crate::world::BlockType;

/// Trait that will be used as generic interface to return block type to any terrain with Cartesian coordinates
/// each struct should implement the trait based on struct fields, in this file are represented example structs to show how trait can be used
/// In future will be implemented for World struct as well
/// IMPORTANT! Works only in 2d, maybe should be renamed to TerrainSource2D
pub trait TerrainSource {
    fn sample(&self, world_x: i32, world_y: i32) -> BlockType;
}

pub struct UniformTerrain {
    block_type: BlockType,
}

impl UniformTerrain {
    pub fn new(block_type: BlockType) -> Self {
        UniformTerrain { block_type }
    }
}

impl TerrainSource for UniformTerrain {
    fn sample(&self, _world_x: i32, _world_y: i32) -> BlockType {
        self.block_type
    }
}

pub struct CheckerboardTerrain {
    block_types: [BlockType; 2],
}

impl CheckerboardTerrain {
    fn determine_block_type(coords: [i32; 2], block_types: [BlockType; 2]) -> BlockType {
        if coords[0].rem_euclid(2) == coords[1].rem_euclid(2) {
            block_types[0]
        } else {
            block_types[1]
        }
    }

    pub fn new(block_types: [BlockType; 2]) -> Self {
        CheckerboardTerrain { block_types }
    }
}

impl TerrainSource for CheckerboardTerrain {
    fn sample(&self, world_x: i32, world_y: i32) -> BlockType {
        Self::determine_block_type([world_x, world_y], self.block_types)
    }
}

pub fn sample_row<T: TerrainSource>(
    source: &T,
    world_y: i32,
    start_x: i32,
    width: usize,
) -> Vec<BlockType> {
    // `map` is lazy; `collect` drives the iteration and stores the sampled blocks in a vector.
    (0..width)
        .map(|offset| {
            let offset_i32 = i32::try_from(offset).expect("terrain row offset does not fit in i32");

            let x = start_x
                .checked_add(offset_i32)
                .expect("terrain row coordinate overflowed i32");

            source.sample(x, world_y)
        })
        .collect()
}

pub fn select_blocks<F>(blocks: &[BlockType], predicate: F) -> Vec<BlockType>
where
    F: Fn(BlockType) -> bool,
{
    blocks
        .iter()
        .copied()
        .filter(|item| predicate(*item))
        .collect()
}

pub fn transform_blocks<T, F>(blocks: &[BlockType], transform: F) -> Vec<T>
where
    F: Fn(BlockType) -> T,
{
    blocks.iter().copied().map(transform).collect()
}

pub fn count_block_type(blocks: &[BlockType], selected_block_type: BlockType) -> usize {
    blocks.iter().copied().fold(0usize, |acc, block| {
        acc + usize::from(block == selected_block_type)
    })
}

pub fn pipeline_demo() -> (Vec<BlockType>, Vec<char>, usize) {
    let terrain = CheckerboardTerrain::new([BlockType::Grass, BlockType::Sand]);

    let sample = sample_row(&terrain, 0, 0, 6);

    let wanted = BlockType::Grass;

    let select_blocks_predicate = |block_type: BlockType| block_type == wanted;

    let grass_blocks = select_blocks(&sample, select_blocks_predicate);

    let transform_blocks_predicate = |block_type: BlockType| match block_type {
        BlockType::Air => ' ',
        BlockType::Dirt => 'D',
        BlockType::Grass => 'G',
        BlockType::Stone => 'S',
        BlockType::Water => 'W',
        BlockType::Sand => 'A',
    };

    let transform_result = transform_blocks(&sample, transform_blocks_predicate);

    let sand_count = count_block_type(&sample, BlockType::Sand);

    (grass_blocks, transform_result, sand_count)
}

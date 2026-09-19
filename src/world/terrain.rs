use crate::world::BlockType;
use noise::{NoiseFn, Perlin};

pub struct Terrain {
    noise: Perlin,
    min_height: i32,
    max_height: i32,
}

impl Terrain {
    /// Panics if `min_height > max_height`. Bounds are inclusive.
    pub fn new(seed: u32, min_height: i32, max_height: i32) -> Self {
        assert!(
            min_height <= max_height,
            "minimum height exceeds maximum height"
        );
        Self {
            noise: Perlin::new(seed),
            min_height,
            max_height,
        }
    }

    /// Returns surface Y within the configured inclusive height bounds.
    pub fn height_at(&self, world_x: i32, world_z: i32) -> i32 {
        const FREQUENCY: f64 = 0.01;

        let value = self.noise.get([
            f64::from(world_x) * FREQUENCY,
            f64::from(world_z) * FREQUENCY,
        ]);
        let normalized = ((value + 1.0) / 2.0).clamp(0.0, 1.0);
        let range = f64::from(self.max_height) - f64::from(self.min_height);
        (f64::from(self.min_height) + normalized * range).floor() as i32
    }

    pub fn height_to_ascii(height: i32) -> char {
        match height {
            i32::MIN..0 => '.',
            0..30 => ':',
            30..60 => '-',
            60..90 => '=',
            90..120 => '+',
            120..150 => '*',
            150..180 => '#',
            180..210 => '%',
            _ => '@',
        }
    }
}

pub trait TerrainSource {
    fn sample(&self, world_x: i32, world_y: i32, world_z: i32) -> BlockType;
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
    fn sample(&self, _world_x: i32, _world_y: i32, _world_z: i32) -> BlockType {
        self.block_type
    }
}

pub struct CheckerboardTerrain {
    block_types: [BlockType; 2],
}

impl CheckerboardTerrain {
    fn determine_block_type(coords: [i32; 3], block_types: [BlockType; 2]) -> BlockType {
        if (coords[0] ^ coords[1] ^ coords[2]) & 1 == 0 {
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
    fn sample(&self, world_x: i32, world_y: i32, world_z: i32) -> BlockType {
        Self::determine_block_type([world_x, world_y, world_z], self.block_types)
    }
}

pub fn sample_row<T: TerrainSource>(
    source: &T,
    world_y: i32,
    world_z: i32,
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

            source.sample(x, world_y, world_z)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_are_repeatable_and_depend_on_seed_and_both_horizontal_axes() {
        let heights = |seed, along_x| {
            let terrain = Terrain::new(seed, 32, 96);
            (-100..=100)
                .map(|coordinate| {
                    if along_x {
                        terrain.height_at(coordinate, 17)
                    } else {
                        terrain.height_at(17, coordinate)
                    }
                })
                .collect::<Vec<_>>()
        };

        let row = heights(42, true);
        let column = heights(42, false);
        assert_eq!(row, heights(42, true));
        assert_eq!(column, heights(42, false));
        assert_ne!(row, heights(43, true));
        assert!(row.windows(2).any(|pair| pair[0] != pair[1]));
        assert!(column.windows(2).any(|pair| pair[0] != pair[1]));
        assert!(
            row.iter()
                .chain(&column)
                .all(|height| (32..=96).contains(height))
        );
        assert_eq!(Terrain::new(42, 32, 96).height_at(0, 0), 64);
    }

    #[test]
    fn configurable_height_bounds() {
        for (min, max) in [(-64, 319), (-100, -20), (7, 7), (i32::MIN, i32::MAX)] {
            let terrain = Terrain::new(42, min, max);
            for x in -100..=100 {
                assert!((min..=max).contains(&terrain.height_at(x, 17)));
            }
            let midpoint = ((f64::from(min) + f64::from(max)) / 2.0).floor() as i32;
            assert_eq!(terrain.height_at(0, 0), midpoint);
        }
        assert!(std::panic::catch_unwind(|| Terrain::new(42, 10, 9)).is_err());
    }

    #[test]
    fn uniform_terrain_ignores_coordinates() {
        let terrain = UniformTerrain::new(BlockType::Stone);

        assert_eq!(terrain.sample(0, 0, 0), BlockType::Stone);
        assert_eq!(terrain.sample(17, 42, 0), BlockType::Stone);
        assert_eq!(terrain.sample(-9, -23, 0), BlockType::Stone);
    }

    #[test]
    fn checkerboard_alternates_across_origin_neighbors() {
        let terrain = CheckerboardTerrain::new([BlockType::Grass, BlockType::Sand]);

        assert_eq!(terrain.sample(0, 0, 0), BlockType::Grass);
        assert_eq!(terrain.sample(1, 0, 0), BlockType::Sand);
        assert_eq!(terrain.sample(0, 1, 0), BlockType::Sand);
        assert_eq!(terrain.sample(1, 1, 0), BlockType::Grass);
        assert_eq!(terrain.sample(0, 0, 1), BlockType::Sand);
        assert_eq!(terrain.sample(0, 0, -1), BlockType::Sand);
        assert_eq!(terrain.sample(0, 0, -2), BlockType::Grass);
        assert_eq!(
            sample_row(&terrain, 0, -1, 0, 2),
            vec![BlockType::Sand, BlockType::Grass]
        );
    }

    #[test]
    fn checkerboard_handles_negative_world_coordinates() {
        let terrain = CheckerboardTerrain::new([BlockType::Grass, BlockType::Sand]);

        assert_eq!(terrain.sample(-1, 0, 0), BlockType::Sand);
        assert_eq!(terrain.sample(0, -1, 0), BlockType::Sand);
        assert_eq!(terrain.sample(-1, -1, 0), BlockType::Grass);
        assert_eq!(terrain.sample(-2, -1, 0), BlockType::Sand);
    }

    #[test]
    fn sample_row_works_with_uniform_terrain() {
        let terrain = UniformTerrain::new(BlockType::Water);

        let row = sample_row(&terrain, -7, 0, 10, 4);

        assert_eq!(row, vec![BlockType::Water; 4]);
    }

    #[test]
    fn sample_row_preserves_checkerboard_coordinate_order() {
        let terrain = CheckerboardTerrain::new([BlockType::Grass, BlockType::Sand]);

        let row = sample_row(&terrain, 0, 0, -2, 5);

        assert_eq!(
            row,
            vec![
                BlockType::Grass,
                BlockType::Sand,
                BlockType::Grass,
                BlockType::Sand,
                BlockType::Grass,
            ]
        );
    }

    #[test]
    fn sample_row_with_zero_width_is_empty() {
        let terrain = UniformTerrain::new(BlockType::Dirt);

        assert_eq!(sample_row(&terrain, 0, 0, 0, 0), Vec::<BlockType>::new());
    }

    #[test]
    fn select_blocks_captures_filter_and_borrows_input() {
        let blocks = vec![
            BlockType::Grass,
            BlockType::Sand,
            BlockType::Grass,
            BlockType::Stone,
            BlockType::Grass,
        ];
        let wanted = BlockType::Grass;

        let selected = select_blocks(&blocks, |block| block == wanted);

        assert_eq!(selected, vec![BlockType::Grass; 3]);
        assert_eq!(blocks[1], BlockType::Sand);
    }

    #[test]
    fn select_blocks_preserves_order_of_distinct_matches() {
        let blocks = [
            BlockType::Stone,
            BlockType::Water,
            BlockType::Grass,
            BlockType::Stone,
            BlockType::Air,
            BlockType::Sand,
        ];

        let selected = select_blocks(&blocks, |block| {
            matches!(block, BlockType::Grass | BlockType::Stone | BlockType::Sand)
        });

        assert_eq!(
            selected,
            vec![
                BlockType::Stone,
                BlockType::Grass,
                BlockType::Stone,
                BlockType::Sand,
            ]
        );
    }

    #[test]
    fn select_blocks_handles_no_matches_and_empty_input() {
        let blocks = [BlockType::Dirt, BlockType::Stone];

        assert_eq!(
            select_blocks(&blocks, |block| block == BlockType::Water),
            Vec::<BlockType>::new()
        );
        assert_eq!(
            select_blocks(&[], |block| block == BlockType::Water),
            Vec::<BlockType>::new()
        );
    }

    #[test]
    fn transform_blocks_supports_different_output_types() {
        let blocks = [BlockType::Grass, BlockType::Sand, BlockType::Stone];

        let display = transform_blocks(&blocks, block_to_char);
        let is_not_sand = transform_blocks(&blocks, |block| block != BlockType::Sand);

        assert_eq!(display, vec!['G', 'A', 'S']);
        assert_eq!(is_not_sand, vec![true, false, true]);
    }

    #[test]
    fn transform_blocks_handles_empty_input() {
        let transformed: Vec<char> = transform_blocks(&[], block_to_char);

        assert_eq!(transformed, Vec::<char>::new());
    }

    #[test]
    fn count_block_type_counts_present_absent_and_empty_values() {
        let blocks = [
            BlockType::Grass,
            BlockType::Sand,
            BlockType::Grass,
            BlockType::Stone,
            BlockType::Grass,
        ];

        assert_eq!(count_block_type(&blocks, BlockType::Grass), 3usize);
        assert_eq!(count_block_type(&blocks, BlockType::Water), 0usize);
        assert_eq!(count_block_type(&[], BlockType::Grass), 0usize);
    }

    #[test]
    fn complete_checkerboard_terrain_pipeline() {
        let terrain = CheckerboardTerrain::new([BlockType::Grass, BlockType::Sand]);
        let row = sample_row(&terrain, 0, 0, 0, 6);
        let wanted = BlockType::Grass;

        let grass = select_blocks(&row, |block| block == wanted);
        let display = transform_blocks(&row, block_to_char);
        let sand_count = count_block_type(&row, BlockType::Sand);

        assert_eq!(row.len(), 6);
        assert_eq!(grass, vec![BlockType::Grass; 3]);
        assert_eq!(display, vec!['G', 'A', 'G', 'A', 'G', 'A']);
        assert_eq!(sand_count, 3);
    }

    fn block_to_char(block: BlockType) -> char {
        match block {
            BlockType::Air => ' ',
            BlockType::Dirt => 'D',
            BlockType::Grass => 'G',
            BlockType::Stone => 'S',
            BlockType::Water => 'W',
            BlockType::Sand => 'A',
        }
    }
}

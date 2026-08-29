use super::Block;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChunkCoord {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl ChunkCoord {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub fn neighbor(&self, dx: i32, dy: i32, dz: i32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            z: self.z + dz,
        }
    }

    pub fn origin_block(&self, chunk_size: i32) -> [i32; 3] {
        [self.x, self.y, self.z].map(|item| item * chunk_size)
    }

    pub fn position_in_chunk(world_pos: [f32; 3], chunk_size: i32) -> Self {
        let world_x = world_pos[0].floor() as i32;
        let world_y = world_pos[1].floor() as i32;

        Self {
            x: world_x.rem_euclid(chunk_size),
            y: world_y.rem_euclid(chunk_size),
            z: 0,
        }
    }
}

#[derive(PartialEq, Debug)]
pub struct Chunk {
    pub chunk_size: i32,
    pub blocks: Vec<Block>,
    pub indexes: [i32; 2],
}

impl Chunk {
    // get chunk coordinates for block by blocks world coordinates
    pub fn chunk_indexes(world_coords: [f32; 3], chunk_size: i32) -> (i32, i32) {
        let chunk_x_index = (world_coords[0] / chunk_size as f32).floor() as i32;
        let chunk_y_index = (world_coords[1] / chunk_size as f32).floor() as i32;

        (chunk_x_index, chunk_y_index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_indexes_returns_origin_chunk_at_zero() {
        assert_eq!(Chunk::chunk_indexes([0.0, 0.0, 0.0], 10), (0, 0));
    }

    #[test]
    fn chunk_indexes_stays_in_origin_chunk_before_positive_boundary() {
        assert_eq!(Chunk::chunk_indexes([9.9, 9.9, 0.0], 10), (0, 0));
    }

    #[test]
    fn chunk_indexes_moves_to_next_chunk_at_positive_boundary() {
        assert_eq!(Chunk::chunk_indexes([10.0, 10.0, 0.0], 10), (1, 1));
    }

    #[test]
    fn chunk_indexes_uses_previous_chunk_for_small_negative_coordinates() {
        assert_eq!(Chunk::chunk_indexes([-0.1, -0.1, 0.0], 10), (-1, -1));
    }

    #[test]
    fn chunk_indexes_returns_negative_chunk_at_exact_boundary() {
        assert_eq!(Chunk::chunk_indexes([-10.0, -10.0, 0.0], 10), (-1, -1));
    }

    #[test]
    fn position_in_chunk_test() {
        #[derive(Debug)]
        struct TestData {
            input: [f32; 3],
            output: [i32; 3],
        }

        let chunk_size: i32 = 10;

        let test_data: [TestData; 5] = [
            TestData {
                input: [0f32, 0f32, 0f32],
                output: [0, 0, 0],
            },
            TestData {
                input: [9f32, 9f32, 9f32],
                output: [9, 9, 0],
            },
            TestData {
                input: [10f32, 10f32, 10f32],
                output: [0, 0, 0],
            },
            TestData {
                input: [-0.1f32, -0.1f32, -0.1f32],
                output: [9, 9, 0],
            },
            TestData {
                input: [-10f32, -10f32, -10f32],
                output: [0, 0, 0],
            },
        ];

        for test in test_data {
            let chunk_coord = ChunkCoord::position_in_chunk(test.input, chunk_size);

            let output_chunk = ChunkCoord::new(test.output[0], test.output[1], test.output[2]);

            assert_eq!(chunk_coord, output_chunk);
        }
    }
}

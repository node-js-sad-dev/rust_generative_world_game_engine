#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BlockCoords {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl BlockCoords {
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

    pub fn world_position(&self, chunk_pos: [i32; 3], chunk_size: i32) -> [i64; 3] {
        [
            i64::from(chunk_pos[0]) * i64::from(chunk_size) + i64::from(self.x),
            i64::from(chunk_pos[1]) * i64::from(chunk_size) + i64::from(self.y),
            i64::from(chunk_pos[2]) * i64::from(chunk_size) + i64::from(self.z),
        ]
    }

    pub fn from_world_position(world_pos: [f32; 3], chunk_size: i32) -> Self {
        let world_x = world_pos[0].floor() as i32;
        let world_y = world_pos[1].floor() as i32;
        let world_z = world_pos[2].floor() as i32;

        Self {
            x: world_x.rem_euclid(chunk_size),
            y: world_y.rem_euclid(chunk_size),
            z: world_z.rem_euclid(chunk_size),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Chunk;

    #[test]
    fn world_position_handles_chunk_offsets_and_large_coordinates() {
        let local = BlockCoords::new(3, 7, 2);
        assert_eq!(local.world_position([0, 0, 0], 10), [3, 7, 2]);
        assert_eq!(local.world_position([2, -1, 0], 10), [23, -3, 2]);
        assert_eq!(local.world_position([-1, 2, 0], 16), [-13, 39, 2]);
        assert_eq!(local.world_position([0, 0, -2], 16), [3, 7, -30]);
        assert_eq!(
            local.world_position([i32::MIN, i32::MAX, i32::MIN], 10),
            [-21_474_836_477, 21_474_836_477, -21_474_836_478],
        );
        let world_pos = [-17.0, 39.0, -33.0];
        let chunk_pos = Chunk::chunk_indexes(world_pos, 16);
        assert_eq!(
            BlockCoords::from_world_position(world_pos, 16).world_position(chunk_pos, 16),
            [-17, 39, -33],
        );
    }

    #[test]
    fn from_world_position_test() {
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
                output: [9, 9, 9],
            },
            TestData {
                input: [10f32, 10f32, 10f32],
                output: [0, 0, 0],
            },
            TestData {
                input: [-0.1f32, -0.1f32, -0.1f32],
                output: [9, 9, 9],
            },
            TestData {
                input: [-10f32, -10f32, -10f32],
                output: [0, 0, 0],
            },
        ];

        for test in test_data {
            let local_pos = BlockCoords::from_world_position(test.input, chunk_size);

            let expected_local_pos =
                BlockCoords::new(test.output[0], test.output[1], test.output[2]);

            assert_eq!(local_pos, expected_local_pos);
        }
    }
}

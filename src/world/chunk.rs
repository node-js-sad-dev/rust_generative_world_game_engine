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
    pub fn chunk_indexes(world_coords: [f32; 3], chunk_size: i32) -> (i32, i32) {
        let chunk_x_index = (world_coords[0] / chunk_size as f32).floor() as i32;
        let chunk_y_index = (world_coords[1] / chunk_size as f32).floor() as i32;

        (chunk_x_index, chunk_y_index)
    }
}

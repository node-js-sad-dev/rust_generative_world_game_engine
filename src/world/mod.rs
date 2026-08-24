mod block;
mod chunk;
mod player;
pub mod terrain;

pub use block::{Block, BlockType};
pub use chunk::{Chunk, ChunkCoord};
pub use player::{Player, PlayerState};

use std::io::{Error, ErrorKind};

pub struct World {
    pub chunk_size: i32,
    pub players: Vec<Player>,
    pub chunks: Vec<Chunk>,
}

impl World {
    // For now, z is always zero to keep the learning project two-dimensional.
    pub fn chunk_by_world_coord(&mut self, world_coords: [f32; 3]) -> Result<&mut Chunk, Error> {
        let (chunk_x_index, chunk_y_index) = Chunk::chunk_indexes(world_coords, self.chunk_size);

        if let Some(chunk_index) = self.chunks.iter().position(|chunk| {
            chunk.indexes[0] == chunk_x_index && chunk.indexes[1] == chunk_y_index
        }) {
            return Ok(&mut self.chunks[chunk_index]);
        }

        self.chunks.push(Chunk {
            indexes: [chunk_x_index, chunk_y_index],
            chunk_size: self.chunk_size,
            blocks: vec![],
        });

        self.chunks.last_mut().ok_or_else(|| {
            Error::new(
                ErrorKind::InvalidData,
                "newly inserted chunk could not be retrieved",
            )
        })
    }
}

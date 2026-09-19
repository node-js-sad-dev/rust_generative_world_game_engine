mod block;
mod block_coords;
mod chunk;
mod player;
pub mod terrain;

pub use block::{Block, BlockType};
pub use block_coords::BlockCoords;
pub use chunk::Chunk;
pub use player::{Player, PlayerState};

use std::io::{Error, ErrorKind};

pub const DEFAULT_CHUNK_SIZE: i32 = 10;

pub struct World {
    pub chunk_size: i32,
    pub players: Vec<Player>,
    pub chunks: Vec<Chunk>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_lookup_distinguishes_z_and_reuses_existing_chunks() {
        let mut world = World {
            chunk_size: 10,
            players: vec![],
            chunks: vec![],
        };
        for z in [0.0, 10.0, -0.1, 10.0] {
            let chunk = world.chunk_by_world_coord([0.0, 0.0, z]).unwrap();
            assert_eq!(chunk.chunk_pos, [0, 0, (z / 10.0).floor() as i32]);
        }
        assert_eq!(world.chunks.len(), 3);
    }
}

impl World {
    pub fn chunk_by_world_coord(&mut self, world_coords: [f32; 3]) -> Result<&mut Chunk, Error> {
        let chunk_pos = Chunk::chunk_indexes(world_coords, self.chunk_size);

        if let Some(chunk_index) = self
            .chunks
            .iter()
            .position(|chunk| chunk.chunk_pos == chunk_pos)
        {
            return Ok(&mut self.chunks[chunk_index]);
        }

        self.chunks.push(Chunk {
            chunk_pos,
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

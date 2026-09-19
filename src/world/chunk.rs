use super::Block;

#[derive(PartialEq, Debug)]
pub struct Chunk {
    pub chunk_size: i32,
    pub blocks: Vec<Block>,
    pub chunk_pos: [i32; 3],
}

impl Chunk {
    // get chunk coordinates for block by blocks world coordinates
    pub fn chunk_indexes(world_coords: [f32; 3], chunk_size: i32) -> [i32; 3] {
        world_coords.map(|coord| (coord / chunk_size as f32).floor() as i32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_indexes_returns_origin_chunk_at_zero() {
        assert_eq!(Chunk::chunk_indexes([0.0, 0.0, 0.0], 10), [0, 0, 0]);
    }

    #[test]
    fn chunk_indexes_stays_in_origin_chunk_before_positive_boundary() {
        assert_eq!(Chunk::chunk_indexes([9.9, 9.9, 9.9], 10), [0, 0, 0]);
    }

    #[test]
    fn chunk_indexes_moves_to_next_chunk_at_positive_boundary() {
        assert_eq!(Chunk::chunk_indexes([10.0, 10.0, 10.0], 10), [1, 1, 1]);
    }

    #[test]
    fn chunk_indexes_uses_previous_chunk_for_small_negative_coordinates() {
        assert_eq!(Chunk::chunk_indexes([-0.1, -0.1, -0.1], 10), [-1, -1, -1]);
    }

    #[test]
    fn chunk_indexes_returns_negative_chunk_at_exact_boundary() {
        assert_eq!(
            Chunk::chunk_indexes([-10.0, -10.0, -10.0], 10),
            [-1, -1, -1]
        );
    }
}

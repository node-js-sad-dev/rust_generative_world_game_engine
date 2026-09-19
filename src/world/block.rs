use super::BlockCoords;
use std::io::{Error, ErrorKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockType {
    Air,
    Dirt,
    Grass,
    Stone,
    Water,
    Sand,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Block {
    pub block_type: BlockType,
    pub local_pos: BlockCoords,
}

impl Block {
    pub const ALL_BLOCK_TYPES: [BlockType; 6] = [
        BlockType::Air,
        BlockType::Dirt,
        BlockType::Grass,
        BlockType::Stone,
        BlockType::Water,
        BlockType::Sand,
    ];

    pub fn is_solid(&self) -> bool {
        match self.block_type {
            BlockType::Air | BlockType::Water => false,
            BlockType::Dirt | BlockType::Grass | BlockType::Stone | BlockType::Sand => true,
        }
    }

    pub fn display_char(&self) -> char {
        match self.block_type {
            BlockType::Air => ' ',
            BlockType::Dirt => 'D',
            BlockType::Grass => 'G',
            BlockType::Stone => 'S',
            BlockType::Water => 'W',
            BlockType::Sand => 'A',
        }
    }

    pub fn hardness(&self) -> u8 {
        match self.block_type {
            BlockType::Air | BlockType::Water => 0,
            BlockType::Dirt | BlockType::Grass | BlockType::Sand => 1,
            BlockType::Stone => 3,
        }
    }

    pub fn parse(value: &str) -> Result<BlockType, &str> {
        match value.to_lowercase().trim() {
            "air" => Ok(BlockType::Air),
            "dirt" => Ok(BlockType::Dirt),
            "grass" => Ok(BlockType::Grass),
            "stone" => Ok(BlockType::Stone),
            "water" => Ok(BlockType::Water),
            "sand" => Ok(BlockType::Sand),
            _ => Err("Unknown block type, unable to convert"),
        }
    }

    pub fn parse_char(value: &char) -> Result<BlockType, Error> {
        match value.to_ascii_uppercase() {
            ' ' => Ok(BlockType::Air),
            'D' => Ok(BlockType::Dirt),
            'G' => Ok(BlockType::Grass),
            'S' => Ok(BlockType::Stone),
            'W' => Ok(BlockType::Water),
            'A' => Ok(BlockType::Sand),
            c => Err(Error::new(
                ErrorKind::InvalidInput,
                format!("Invalid block character: {c}"),
            )),
        }
    }

    pub fn block_by_coords(
        chunk_pos: [i32; 3],
        local_pos: BlockCoords,
        seed: u32,
        chunk_size: i32,
    ) -> Block {
        let [world_x, world_y, world_z] = local_pos.world_position(chunk_pos, chunk_size);
        let mut value = u64::from(seed)
            ^ ((world_x as u32 as u64) << 32)
            ^ world_y as u32 as u64
            ^ (world_z as u64).wrapping_mul(0x9e3779b97f4a7c15);
        value = value.wrapping_add(0x9e3779b97f4a7c15);
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^= value >> 31;

        Block {
            block_type: Block::ALL_BLOCK_TYPES
                [(value % Block::ALL_BLOCK_TYPES.len() as u64) as usize],
            local_pos,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_uses_the_supplied_chunk_size() {
        for x in 0..16 {
            let local = BlockCoords::new(x, 0, 0);
            assert_eq!(
                Block::block_by_coords([1, -1, 1], local, 42, 16).block_type,
                Block::block_by_coords([2, -2, 2], local, 42, 8).block_type,
            );
        }
    }

    #[test]
    fn block_parse_test() {
        assert_eq!(Block::parse(" AiR "), Ok(BlockType::Air));

        assert_eq!(Block::parse("dirt"), Ok(BlockType::Dirt));

        assert_eq!(Block::parse("gRass"), Ok(BlockType::Grass));

        assert_eq!(Block::parse("Stone            "), Ok(BlockType::Stone));

        assert_eq!(Block::parse("             Water"), Ok(BlockType::Water));

        assert_eq!(Block::parse(" Sand "), Ok(BlockType::Sand));

        assert!(Block::parse("wqweqeqwe").is_err());
    }

    #[test]
    fn block_parse_char_test() {
        let valid_cases = [
            (' ', BlockType::Air),
            ('D', BlockType::Dirt),
            ('G', BlockType::Grass),
            ('S', BlockType::Stone),
            ('W', BlockType::Water),
            ('A', BlockType::Sand),
            ('g', BlockType::Grass),
        ];

        for (input, expected) in valid_cases {
            assert_eq!(Block::parse_char(&input).unwrap(), expected);
        }

        let error = Block::parse_char(&'U').expect_err("unknown character should return an error");

        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert!(error.to_string().contains('U'));
    }
}

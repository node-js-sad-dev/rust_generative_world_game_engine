use super::ChunkCoord;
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
    pub chunk_coord: ChunkCoord,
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
}

#[cfg(test)]
mod tests {
    use super::*;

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

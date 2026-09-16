mod args;
mod stats;

use self::args::parse_args;
use self::stats::print_world_stats;
use crate::world::{Block, Chunk, ChunkCoord, World};
use std::{collections::HashMap, fs};

const WORLD_CHUNK_SIZE: i32 = 10;

enum CliMode {
    Map,
    Seed,
}

struct CliOptions {
    mode: CliMode,
    value: String,
}

fn handle_map(file_path: String) -> Result<(), String> {
    let file_content = fs::read_to_string(&file_path)
        .map_err(|err| format!("Could not read map file '{file_path}': {err}"))?;

    let first_line = file_content
        .lines()
        .next()
        .ok_or_else(|| format!("Map file '{file_path}' is empty."))?;

    let first_line_length = first_line.chars().count();

    let mut blocks_by_chunk: HashMap<(i32, i32), Vec<Block>> = HashMap::new();

    for (row_index, row) in file_content.lines().enumerate() {
        let row_size = row.chars().count();

        if row_size != first_line_length {
            return Err(format!(
                "Map row {} has width {row_size}, but width {first_line_length} was expected.",
                row_index + 1
            ));
        }

        for (char_index, char) in row.chars().enumerate() {
            let block_type = Block::parse_char(&char).map_err(|err| {
                format!(
                    "{err} at row {}, column {} in map file '{file_path}'.",
                    row_index + 1,
                    char_index + 1
                )
            })?;
            let world_pos = [char_index as f32, row_index as f32, 0f32];
            let (chunk_x, chunk_y) = Chunk::chunk_indexes(world_pos, WORLD_CHUNK_SIZE);
            let chunk_coord = ChunkCoord::position_in_chunk(world_pos, WORLD_CHUNK_SIZE);

            let block = Block {
                block_type,
                chunk_coord,
            };

            blocks_by_chunk
                .entry((chunk_x, chunk_y))
                .or_default()
                .push(block);
        }
    }

    let mut chunks = blocks_by_chunk
        .into_iter()
        .map(|((chunk_x, chunk_y), blocks)| Chunk {
            indexes: [chunk_x, chunk_y],
            chunk_size: WORLD_CHUNK_SIZE,
            blocks,
        })
        .collect::<Vec<Chunk>>();

    chunks.sort_by_key(|chunk| (chunk.indexes[0], chunk.indexes[1]));

    let world = World {
        players: vec![],
        chunk_size: WORLD_CHUNK_SIZE,
        chunks,
    };

    print_world_stats(&world, CliMode::Map, &file_path);

    Ok(())
}

fn parse_seed(value: &str) -> Result<u64, String> {
    match value.parse::<u64>() {
        Ok(seed) => Ok(seed),
        Err(_) => {
            let file_content = fs::read_to_string(&value)
                .map_err(|err| format!("Could not read seed file '{value}': {err}"))?;

            file_content
                .trim()
                .parse::<u64>()
                .map_err(|err| format!("Invalid seed in file '{value}': {err}"))
        }
    }
}

fn get_block(chunk_coords: [i32; 2], block_coords: ChunkCoord, seed: u64) -> Block {
    let world_x =
        i64::from(chunk_coords[0]) * i64::from(WORLD_CHUNK_SIZE) + i64::from(block_coords.x);
    let world_y =
        i64::from(chunk_coords[1]) * i64::from(WORLD_CHUNK_SIZE) + i64::from(block_coords.y);
    let mut value = seed ^ ((world_x as u32 as u64) << 32) ^ world_y as u32 as u64;
    value = value.wrapping_add(0x9e3779b97f4a7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^= value >> 31;

    Block {
        block_type: Block::ALL_BLOCK_TYPES[(value % Block::ALL_BLOCK_TYPES.len() as u64) as usize],
        chunk_coord: block_coords,
    }
}

fn handle_seed(value: String) -> Result<(), String> {
    const CHUNKS_PER_AXIS: i32 = 100;

    let seed = parse_seed(&*value)?;

    let mut chunks: Vec<Chunk> = vec![];

    for i in 0..CHUNKS_PER_AXIS {
        for j in 0..CHUNKS_PER_AXIS {
            let mut blocks = Vec::new();
            for x in 0..WORLD_CHUNK_SIZE {
                for y in 0..WORLD_CHUNK_SIZE {
                    blocks.push(get_block([i, j], ChunkCoord::new(x, y, 0), seed));
                }
            }

            chunks.push(Chunk {
                indexes: [i, j],
                chunk_size: WORLD_CHUNK_SIZE,
                blocks,
            })
        }
    }

    let world = World {
        players: vec![],
        chunk_size: WORLD_CHUNK_SIZE,
        chunks,
    };

    print_world_stats(&world, CliMode::Seed, &seed.to_string());

    Ok(())
}

fn parse_options(mut args: HashMap<String, String>) -> Result<CliOptions, String> {
    if args.iter().len() > 1 {
        return Err("More than one application mode was passed, application accept --map OR --seed, not both at the same time.".to_string());
    }

    if let Some(value) = args.remove("map") {
        return Ok(CliOptions {
            mode: CliMode::Map,
            value,
        });
    }

    if let Some(value) = args.remove("seed") {
        return Ok(CliOptions {
            mode: CliMode::Seed,
            value,
        });
    }

    Err("Either map or seed arg are required for application to run. Usage: rust_learn --map <path> for map and rust_learn --seed <path> | <seed_number> for seed.".to_string())
}

pub fn run(args: Vec<String>) -> Result<(), String> {
    let parsed_args = parse_args(args)?;

    let options = parse_options(parsed_args)?;

    match options.mode {
        CliMode::Seed => handle_seed(options.value)?,
        CliMode::Map => handle_map(options.value)?,
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_block_is_repeatable_varies_with_inputs_and_uses_local_coordinates() {
        let row = |chunk_coords, seed| {
            (0..WORLD_CHUNK_SIZE)
                .map(|x| get_block(chunk_coords, ChunkCoord::new(x, 0, 0), seed).block_type)
                .collect::<Vec<_>>()
        };
        assert_eq!(row([0, 0], 42), row([0, 0], 42));
        assert_ne!(row([0, 0], 42), row([0, 0], 43));
        assert_ne!(row([0, 0], 42), row([1, 0], 42));
        assert_ne!(row([0, 0], 42), row([0, 1], 42));
        let next_row = (0..WORLD_CHUNK_SIZE)
            .map(|x| get_block([0, 0], ChunkCoord::new(x, 1, 0), 42).block_type)
            .collect::<Vec<_>>();
        assert_ne!(row([0, 0], 42), next_row);
        assert!(row([0, 0], 42).windows(2).any(|pair| pair[0] != pair[1]));
        let local = ChunkCoord::new(9, 3, 0);
        assert_eq!(get_block([-1, 1], local, 42).chunk_coord, local);
        assert_eq!(
            get_block([i32::MIN, i32::MAX], local, u64::MAX).chunk_coord,
            local
        );
    }

    #[test]
    fn parse_seed_accepts_numbers_and_files_and_returns_errors() {
        assert_eq!(parse_seed("0"), Ok(0));
        assert_eq!(parse_seed("42"), Ok(42));
        assert_eq!(parse_seed(&*u64::MAX.to_string()), Ok(u64::MAX));

        let path = std::env::temp_dir().join(format!("rust_learn_seed_{}.txt", std::process::id()));
        let value = path.to_string_lossy().into_owned();
        fs::write(&path, "42\r\n").unwrap();
        let valid = parse_seed(&*value.clone());
        fs::write(&path, "not a number").unwrap();
        let invalid = parse_seed(&*value.clone());
        fs::write(&path, " \r\n").unwrap();
        let empty = parse_seed(&*value.clone());
        fs::write(&path, "18446744073709551616").unwrap();
        let overflow = parse_seed(&*value.clone());
        fs::remove_file(&path).unwrap();
        let missing = parse_seed(&*value);

        assert_eq!(valid, Ok(42));
        assert!(invalid.unwrap_err().contains("Invalid seed"));
        assert!(empty.unwrap_err().contains("Invalid seed"));
        assert!(overflow.unwrap_err().contains("Invalid seed"));
        assert!(missing.unwrap_err().contains("Could not read seed file"));
    }
}

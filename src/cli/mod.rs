mod args;
mod stats;

use self::args::parse_args;
use self::stats::print_world_stats;
use crate::world::terrain::Terrain;
use crate::world::{Block, BlockCoords, Chunk, DEFAULT_CHUNK_SIZE, World};
use std::{collections::HashMap, fs};

enum CliMode {
    Map,
    Seed,
}

struct CliOptions {
    mode: CliMode,
    value: String,
}

fn handle_map(file_path: String) -> Result<(), String> {
    let chunk_size = DEFAULT_CHUNK_SIZE;
    let file_content = fs::read_to_string(&file_path)
        .map_err(|err| format!("Could not read map file '{file_path}': {err}"))?;

    let first_line = file_content
        .lines()
        .next()
        .ok_or_else(|| format!("Map file '{file_path}' is empty."))?;

    let first_line_length = first_line.chars().count();

    let mut blocks_by_chunk: HashMap<[i32; 3], Vec<Block>> = HashMap::new();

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
            let chunk_pos = Chunk::chunk_indexes(world_pos, chunk_size);
            let local_pos = BlockCoords::from_world_position(world_pos, chunk_size);

            let block = Block {
                block_type,
                local_pos,
            };

            blocks_by_chunk.entry(chunk_pos).or_default().push(block);
        }
    }

    let mut chunks = blocks_by_chunk
        .into_iter()
        .map(|(chunk_pos, blocks)| Chunk {
            chunk_pos,
            chunk_size,
            blocks,
        })
        .collect::<Vec<Chunk>>();

    chunks.sort_by_key(|chunk| chunk.chunk_pos);

    let world = World {
        players: vec![],
        chunk_size,
        chunks,
    };

    print_world_stats(&world, CliMode::Map, &file_path);

    Ok(())
}

fn parse_seed(value: &str) -> Result<u32, String> {
    match value.parse::<u32>() {
        Ok(seed) => Ok(seed),
        Err(_) => {
            let file_content = fs::read_to_string(&value)
                .map_err(|err| format!("Could not read seed file '{value}': {err}"))?;

            file_content
                .trim()
                .parse::<u32>()
                .map_err(|err| format!("Invalid seed in file '{value}': {err}"))
        }
    }
}

fn handle_seed(value: String) -> Result<(), String> {
    const CHUNKS_PER_AXIS: i32 = 10;
    let seed = parse_seed(&value)?;
    let chunk_size = DEFAULT_CHUNK_SIZE;
    let mut chunks = Vec::new();
    for chunk_x in 0..CHUNKS_PER_AXIS {
        for chunk_y in 0..CHUNKS_PER_AXIS {
            for chunk_z in 0..CHUNKS_PER_AXIS {
                let chunk_pos = [chunk_x, chunk_y, chunk_z];
                let mut blocks = Vec::new();
                for x in 0..chunk_size {
                    for y in 0..chunk_size {
                        for z in 0..chunk_size {
                            blocks.push(Block::block_by_coords(
                                chunk_pos,
                                BlockCoords::new(x, y, z),
                                seed,
                                chunk_size,
                            ));
                        }
                    }
                }
                chunks.push(Chunk {
                    chunk_pos,
                    chunk_size,
                    blocks,
                });
            }
        }
    }
    let world = World {
        players: vec![],
        chunk_size,
        chunks,
    };
    print_world_stats(&world, CliMode::Seed, &seed.to_string());

    let terrain = Terrain::new(seed, -64, 319);
    println!("\nHeightmap:");
    for z in 0..24 {
        let row: String = (0..80)
            .map(|x| Terrain::height_to_ascii(terrain.height_at(x, z)))
            .collect();
        println!("{row}");
    }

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
    let options = parse_options(parse_args(args)?)?;
    match options.mode {
        CliMode::Seed => handle_seed(options.value),
        CliMode::Map => handle_map(options.value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_block_is_repeatable_varies_with_inputs_and_uses_local_coordinates() {
        let row = |chunk_pos, seed| {
            (0..DEFAULT_CHUNK_SIZE)
                .map(|x| {
                    Block::block_by_coords(
                        chunk_pos,
                        BlockCoords::new(x, 0, 0),
                        seed,
                        DEFAULT_CHUNK_SIZE,
                    )
                    .block_type
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(row([0, 0, 0], 42), row([0, 0, 0], 42));
        assert_ne!(row([0, 0, 0], 42), row([0, 0, 0], 43));
        assert_ne!(row([0, 0, 0], 42), row([1, 0, 0], 42));
        assert_ne!(row([0, 0, 0], 42), row([0, 1, 0], 42));
        assert_ne!(row([0, 0, 0], 42), row([0, 0, 1], 42));
        let next_layer = (0..DEFAULT_CHUNK_SIZE)
            .map(|x| {
                Block::block_by_coords([0, 0, 0], BlockCoords::new(x, 0, 1), 42, DEFAULT_CHUNK_SIZE)
                    .block_type
            })
            .collect::<Vec<_>>();
        assert_ne!(row([0, 0, 0], 42), next_layer);
        let next_row = (0..DEFAULT_CHUNK_SIZE)
            .map(|x| {
                Block::block_by_coords([0, 0, 0], BlockCoords::new(x, 1, 0), 42, DEFAULT_CHUNK_SIZE)
                    .block_type
            })
            .collect::<Vec<_>>();
        assert_ne!(row([0, 0, 0], 42), next_row);
        assert!(row([0, 0, 0], 42).windows(2).any(|pair| pair[0] != pair[1]));
        let local = BlockCoords::new(9, 3, 0);
        assert_eq!(
            Block::block_by_coords([-1, 1, 0], local, 42, DEFAULT_CHUNK_SIZE).local_pos,
            local
        );
        assert_eq!(
            Block::block_by_coords([i32::MIN, i32::MAX, 0], local, u32::MAX, DEFAULT_CHUNK_SIZE)
                .local_pos,
            local
        );
    }

    #[test]
    fn parse_seed_accepts_numbers_and_files_and_returns_errors() {
        assert_eq!(parse_seed("0"), Ok(0));
        assert_eq!(parse_seed("42"), Ok(42));
        assert_eq!(parse_seed(&*u32::MAX.to_string()), Ok(u32::MAX));
        assert!(parse_seed("4294967296").is_err());
        assert!(parse_seed("-1").is_err());

        let path = std::env::temp_dir().join(format!("rust_learn_seed_{}.txt", std::process::id()));
        let value = path.to_string_lossy().into_owned();
        fs::write(&path, "42\r\n").unwrap();
        let valid = parse_seed(&*value.clone());
        fs::write(&path, "4294967295\r\n").unwrap();
        let maximum = parse_seed(&*value.clone());
        fs::write(&path, "not a number").unwrap();
        let invalid = parse_seed(&*value.clone());
        fs::write(&path, " \r\n").unwrap();
        let empty = parse_seed(&*value.clone());
        fs::write(&path, "4294967296").unwrap();
        let overflow = parse_seed(&*value.clone());
        fs::remove_file(&path).unwrap();
        let missing = parse_seed(&*value);

        assert_eq!(valid, Ok(42));
        assert_eq!(maximum, Ok(u32::MAX));
        assert!(invalid.unwrap_err().contains("Invalid seed"));
        assert!(empty.unwrap_err().contains("Invalid seed"));
        assert!(overflow.unwrap_err().contains("Invalid seed"));
        assert!(missing.unwrap_err().contains("Could not read seed file"));
    }
}

mod args;
mod stats;

use self::args::parse_args;
use self::stats::print_world_stats;
use crate::world::{Block, Chunk, ChunkCoord, World};
use std::{collections::HashMap, fs};

struct CliOptions {
    value: String,
}

fn handle_file(file_path: String) -> Result<(), String> {
    const WORLD_CHUNK_SIZE: i32 = 10;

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
        // players vector will be empty for now
        players: vec![],
        chunk_size: WORLD_CHUNK_SIZE,
        chunks,
    };

    print_world_stats(&world, &file_path);

    Ok(())
}

fn parse_options(mut args: HashMap<String, String>) -> Result<CliOptions, String> {
    if let Some(value) = args.remove("map") {
        return Ok(CliOptions { value });
    }

    Err("Option '--map' is required. Usage: rust_learn --map <path>.".to_string())
}

pub fn run(args: Vec<String>) -> Result<(), String> {
    let parsed_args = parse_args(args)?;

    let options = parse_options(parsed_args)?;

    handle_file(options.value)?;

    Ok(())
}

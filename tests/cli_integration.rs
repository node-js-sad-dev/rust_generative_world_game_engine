use rust_learn::cli;
use std::path::PathBuf;

#[test]
fn cli_heightmap_has_dimensions_palette_and_variety() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_rust_learn"))
        .args(["--seed", "42"])
        .output()
        .expect("CLI should run");
    assert!(output.status.success());
    let preview = String::from_utf8(output.stdout).unwrap();
    let (stats, heightmap) = preview.split_once("\nHeightmap:\n").unwrap();
    for expected in [
        "Width: 100",
        "Height: 100",
        "Depth: 100",
        "Total count of chunks: 1000",
        "Total cells: 1000000",
    ] {
        assert!(stats.lines().any(|line| line == expected));
    }
    let block_count: usize = stats
        .lines()
        .filter_map(|line| line.split_once(": "))
        .filter(|(name, _)| ["Air", "Dirt", "Grass", "Stone", "Water", "Sand"].contains(name))
        .map(|(_, count)| count.parse::<usize>().unwrap())
        .sum();
    assert_eq!(block_count, 1_000_000);
    let rows: Vec<_> = heightmap.lines().collect();
    assert_eq!(rows.len(), 24);
    assert!(rows.iter().all(|row| row.len() == 80));
    let shades: std::collections::HashSet<_> = rows.iter().flat_map(|row| row.bytes()).collect();
    assert!(shades.iter().all(|shade| b".:-=+*#%@".contains(shade)));
    assert!(shades.len() > 1);

    let other = std::process::Command::new(env!("CARGO_BIN_EXE_rust_learn"))
        .arg("--seed=43")
        .output()
        .unwrap();
    assert!(other.status.success());
    let other_preview = String::from_utf8(other.stdout).unwrap();
    let (_, other_heightmap) = other_preview.split_once("\nHeightmap:\n").unwrap();
    assert_ne!(rows, other_heightmap.lines().collect::<Vec<_>>());

    let path = std::env::temp_dir().join(format!("heightmap_seed_{}.txt", std::process::id()));
    std::fs::write(&path, "42\n").unwrap();
    let from_file = std::process::Command::new(env!("CARGO_BIN_EXE_rust_learn"))
        .arg("--seed")
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(from_file.status.success());
    assert_eq!(preview.as_bytes(), from_file.stdout);
}

fn construct_path(file_name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(file_name)
        .to_str()
        .expect("fixture path must be valid UTF-8")
        .to_owned()
}

#[test]
fn cli_output_includes_mode_details() {
    let map_path = construct_path("valid_map.txt");
    for (option, value, expected) in [
        (
            "--map",
            map_path.as_str(),
            format!("Mode: Map\nFile path: {map_path}\n"),
        ),
        ("--seed", "00042", "Mode: Seed\nSeed: 42\n".to_string()),
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_rust_learn"))
            .args([option, value])
            .output()
            .expect("CLI should run");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .starts_with(&expected)
        );
    }
}

#[test]
fn cli_run_accepts_a_valid_map_file() {
    let valid_map_path = construct_path("valid_map.txt");
    let arguments = vec!["--map".to_string(), valid_map_path];

    cli::run(arguments).expect("a valid map file should be accepted");
}

#[test]
fn cli_run_rejects_an_invalid_map_file() {
    let invalid_map_path = construct_path("invalid_map.txt");
    let arguments = vec!["--map".to_string(), invalid_map_path];

    let error = cli::run(arguments).expect_err("an invalid map file should be rejected");

    assert!(error.contains("Invalid block character: Y"));
    assert!(error.contains("row 5"));
    assert!(error.contains("column 8"));
    assert!(error.contains("invalid_map.txt"));
}

#[test]
fn cli_run_empty_args() {
    let arguments: Vec<String> = vec![];

    let error = cli::run(arguments).expect_err("empty arguments should be rejected");

    assert!(error.contains("--map"));
    assert!(error.contains("required"));
}

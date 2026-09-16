use rust_learn::cli;
use std::path::PathBuf;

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

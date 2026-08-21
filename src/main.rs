use rust_learn::cli;
use std::env;

fn main() {
    if let Err(err) = cli::run(env::args().skip(1).collect()) {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

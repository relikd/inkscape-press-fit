// version: 2026-12-03
use serde::Deserialize;
use std::io::{self, Read};

use press_fit::{Direction, cli};


#[derive(Deserialize)]
struct Input {
    svg: String,
    selected_ids: Vec<String>,
    direction: Direction,

    #[serde(default = "default_padding")]
    padding: f64,

    #[serde(default = "default_interval")]
    interval: f64,

    #[serde(default = "default_tolerance")]
    tolerance: f64,
}

fn default_interval() -> f64 {
    0.2
}

fn default_tolerance() -> f64 {
    0.05
}

fn default_padding() -> f64 {
    0.0
}

fn main() {
    if std::env::args().any(|arg| arg == "--version") {
        println!("{}", env!("CARGO_PKG_VERSION"));
        return;
    }
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut input_json = String::new();
    io::stdin().read_to_string(&mut input_json)?;

    let input: Input = serde_json::from_str(&input_json)?;
    let gap = cli(
        input.svg,
        input.selected_ids,
        input.direction,
        input.padding,
        input.interval,
        input.tolerance,
    ).unwrap_or(-1.0);

    println!("{gap}");
    Ok(())
}

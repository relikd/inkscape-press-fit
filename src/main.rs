// version: 2026-11-27
use serde::Deserialize;
use std::io::{self, Read};
use usvg::{Options, Tree};

use press_fit::{
    Direction,
    contours_for_objects,
    preprocess,
    translation_until_padding,
};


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
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut input_json = String::new();
    io::stdin().read_to_string(&mut input_json)?;

    let input: Input = serde_json::from_str(&input_json)?;
    let tree = Tree::from_str(&input.svg, &Options::default())?;

    let Some(preprocessed) = preprocess(&tree, &input.selected_ids, input.direction) else {
        println!("-1");
        return Ok(())
    };

    let gap = contours_for_objects(
        &preprocessed,
        input.direction,
        input.interval,
        input.tolerance,
    )
    .and_then(|contours| {
        translation_until_padding(
            contours,
            input.direction,
            input.interval,
            input.padding,
        )
    })
    .unwrap_or(-1.0);

    println!("{gap}");
    Ok(())
}

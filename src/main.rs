use std::{fs, path::PathBuf};

use braincrust::BrainCrust;
use clap::Parser;

#[derive(Parser)]
struct Args {
    /// Brainf*k file to runrun
    file: PathBuf,
}


fn main() {
    let args = Args::parse();
    let Ok(input) = fs::read_to_string(args.file) else {
        eprintln!("File not found");
        return;
    };

    let mut braincrust = BrainCrust::new(&input).unwrap();

    braincrust.run().unwrap();
}

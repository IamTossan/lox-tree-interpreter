use clap::Parser;
use lox_tree_interpreter::{run_file, run_repl};

#[derive(Parser, Debug)]
#[command(about, long_about = None)]
struct Args {
    #[arg(value_name = "FILE")]
    path: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.path {
        Some(path) => run_file(&path),
        None => run_repl(),
    }
}

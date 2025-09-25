mod commands;
mod crypto;
mod vault;
use clap::Parser;
use commands::*;

// ARGS
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    command: String,
}

fn main() {
    let args = Args::parse();
    match args.command.as_str() {
        "init" => init_vault(),
        "add" => add_entry(),
        "list" => list_entries(),
        "get" => get_entry(),
        "generate" => generate_password(),
        _ => eprintln!("Unknown command"),
    }
}

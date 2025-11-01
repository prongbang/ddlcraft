mod generator;
mod parser;
mod types;

use clap::{CommandFactory, Parser};
use generator::{generate_go_struct, generate_rust_struct};
use parser::parse_ddl;
use std::fs;

/// ddlcraft — craft structs from SQL DDL
#[derive(Parser)]
#[command(
    name = "ddlcraft",
    version,
    author,
    about = "🧱 ddlcraft — Generate Rust or Go structs from SQL CREATE TABLE DDL"
)]
struct Cmd {
    /// Path to .sql file containing CREATE TABLE DDL
    #[arg(short, long)]
    file: String,

    /// Target language: rust or go
    #[arg(short, long, default_value = "rust")]
    lang: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cmd = Cmd::parse();

    let ddl = fs::read_to_string(&cmd.file)?;
    let table = parse_ddl(&ddl)?;

    match cmd.lang.as_str() {
        "rust" => println!("{}", generate_rust_struct(&table)),
        "go" => println!("{}", generate_go_struct(&table)),
        _ => {
            eprintln!("❌ Unsupported language: {}", cmd.lang);
            Cmd::command().print_help()?;
        }
    }

    Ok(())
}

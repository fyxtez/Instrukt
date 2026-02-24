mod alarm;
mod types;
mod utils;
use utils::*;
mod line_reader;
mod processing;
use line_reader::*;

mod routine;
use routine::*;

use colored::*;
use std::io::{self, Write};

fn main() {
    let path = resolve_config_path("routines.json");

    let config = load_routine_config(path);

    let stream_handle = init_audio_stream();

    // Single stdin reader thread for the whole app lifetime.
    let rx = spawn_stdin_reader();

    show_startup_message();

    loop {
        print!("  {} ", "→".green().bold());
        io::stdout().flush().unwrap();

        let input = match read_line(&rx) {
            Some(s) => s,
            None => break,
        };

        if input.is_empty() {
            continue;
        }

        match input.to_lowercase().as_str() {
            "q" | "quit" | "exit" => break,
            "list" | "ls" | "help" => print_all_triggers(&config),
            _ => match find_routine(&input, &config) {
                Some(routine) => handle_routine(routine, &stream_handle, &rx),
                None => {
                    println!(
                        "\n  {} No routine for \"{}\". Type {} to see triggers.\n",
                        "?".yellow().bold(),
                        input,
                        "list".dimmed()
                    );
                }
            },
        }
    }

    println!("\n  {} See you.\n", "👋".dimmed());
}

fn show_startup_message() {
    println!("\n  {}", "routine-runner".cyan().bold());
    println!("  {}", "What are you doing?".dimmed());
    println!("  {}\n", "'list' = triggers | 'q' = quit".dimmed());
}

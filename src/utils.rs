use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::{path::PathBuf, time::Duration};

use colored::Colorize;

use crate::types::RoutineConfig;

pub fn resolve_config_path(path: &str) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        let beside_exe = exe.parent().unwrap().join(path);
        if beside_exe.exists() {
            return beside_exe;
        }
    }
    PathBuf::from("routines.json")
}

pub fn countdown(total_secs: u64, label: &str) {
    let mut remaining = total_secs;
    let tick = if total_secs >= 120 { 60 } else { 10 };

    while remaining > 0 {
        let mins = remaining / 60;
        let secs = remaining % 60;
        let time_str = if mins > 0 {
            format!("{mins}m {secs:02}s")
        } else {
            format!("{secs}s")
        };

        print!(
            "\r  {} {} — {} remaining   ",
            "⏳".dimmed(),
            label.dimmed(),
            time_str.yellow()
        );
        io::stdout().flush().ok();

        let sleep_for = remaining.min(tick);
        std::thread::sleep(Duration::from_secs(sleep_for));
        remaining -= sleep_for;
    }

    print!("\r{}\r", " ".repeat(70));
    io::stdout().flush().ok();
}

pub fn print_all_triggers(config: &RoutineConfig) {
    println!("\n  📋 {}\n", "Available triggers:".dimmed());
    for r in &config.routines {
        let aliases = if r.aliases.is_empty() {
            String::new()
        } else {
            format!(" ({})", r.aliases.join(", "))
        };
        println!(
            "     {} {}{}",
            "▸".green(),
            r.trigger.bold(),
            aliases.dimmed()
        );
    }
    println!();
}

pub fn load_routine_config<P: AsRef<Path>>(path: P) -> RoutineConfig {
    let data = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        eprintln!(
            "{} Could not find routines.json — place it next to the binary or in the current directory.",
            "✗".red().bold()
        );
        std::process::exit(1);
    });

    serde_json::from_str(&data).unwrap_or_else(|e| {
        eprintln!("{} Invalid routines.json: {}", "✗".red().bold(), e);
        std::process::exit(1);
    })
}

pub fn init_audio_stream() -> Arc<rodio::OutputStream> {
    rodio::OutputStreamBuilder::open_default_stream()
        .map(Arc::new)
        .unwrap_or_else(|e| {
            eprintln!("{} No audio device found: {}", "⚠".yellow().bold(), e);
            std::process::exit(1);
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    /// Helper: get path beside current exe
    fn exe_dir() -> PathBuf {
        std::env::current_exe()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn returns_fallback_when_file_does_not_exist() {
        let result = resolve_config_path("this_file_should_not_exist_123.json");

        assert_eq!(result, PathBuf::from("routines.json"));
    }

    #[test]
    fn returns_file_beside_exe_when_exists() {
        let file_name = "test_config_exists.json";
        let full_path = exe_dir().join(file_name);

        // create temporary file beside exe
        fs::write(&full_path, "{}").unwrap();

        let result = resolve_config_path(file_name);

        assert_eq!(result, full_path);

        // cleanup
        fs::remove_file(full_path).unwrap();
    }

    #[test]
    fn fallback_when_given_file_missing_even_if_exe_ok() {
        let file_name = "definitely_not_existing_456.json";

        let result = resolve_config_path(file_name);

        assert_eq!(result, PathBuf::from("routines.json"));
    }
}

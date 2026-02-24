use std::error::Error;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::Arc;

use colored::Colorize;

const ALARM_FILE: &str = "beep.wav";

pub fn resolve_alarm_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        let beside_exe = exe.parent().unwrap().join(ALARM_FILE);
        if beside_exe.exists() {
            return beside_exe;
        }
    }
    PathBuf::from(ALARM_FILE)
}

pub fn play_sound_(
    file_location: String,
    stream_handle: Arc<rodio::OutputStream>,
) -> Result<(), Box<dyn Error>> {
    let mixer = stream_handle.mixer();
    let file = std::fs::File::open(file_location)?;
    let sink = rodio::play(mixer, BufReader::new(file))?;
    sink.set_volume(0.2);
    sink.sleep_until_end();
    Ok(())
}

pub fn play_alarm(stream_handle: &Arc<rodio::OutputStream>) {
    let path = resolve_alarm_path();
    let path_str = path.to_string_lossy().to_string();
    let handle = Arc::clone(stream_handle);
    std::thread::spawn(move || {
        if let Err(e) = play_sound_(path_str, handle) {
            eprintln!(
                "  {} Could not play {}: {}",
                "⚠".yellow().bold(),
                ALARM_FILE,
                e
            );
        }
    });
}
